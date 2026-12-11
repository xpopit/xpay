package web

import (
	"encoding/json"
	"fmt"
	"html/template"
	"io"
	"io/fs"
	"net/url"
	"path"
	"strings"
	"sync"
	"time"
)

// Renderer renders pages within the layout. A Renderer made by NewThemedRenderer
// can render the same page in any installed theme (and, with the catalogs,
// any language): With returns a view bound to one theme and language.
type Renderer struct {
	reg         *registry
	theme, lang string
}

// NewRenderer parses templates/layout.html plus every other templates/*.html
// page of fsys. It has no themes.
func NewRenderer(fsys fs.FS) (*Renderer, error) {
	reg := &registry{static: fsys, now: time.Now, entries: map[string]*entry{}, alerted: map[string]bool{}}
	if _, err := reg.get("", ""); err != nil {
		return nil, err
	}
	return &Renderer{reg: reg}, nil
}

// ThemedOptions configures NewThemedRenderer.
type ThemedOptions struct {
	Base      fs.FS   // the embedded assets
	CustomDir string  // PAYMUX_DATA_DIR/custom; may be missing
	Themes    *Themes // nil: no themes
	// Alert is told once about each theme that cannot be used (bad theme.json,
	// a template that does not parse); the page then falls back to the
	// embedded look.
	Alert func(theme string, err error)
	// Recheck is how often a theme's files are checked for edits (default 1s;
	// negative: on every render).
	Recheck time.Duration
	Now     func() time.Time
}

// NewThemedRenderer builds a Renderer over embedded -> theme -> custom/.
func NewThemedRenderer(o ThemedOptions) (*Renderer, error) {
	plain, err := NewOverlay(o.Base, o.CustomDir)
	if err != nil {
		return nil, err
	}
	if o.Now == nil {
		o.Now = time.Now
	}
	if o.Recheck == 0 {
		o.Recheck = time.Second
	}
	reg := &registry{base: plain.Base, custom: plain.Custom, themes: o.Themes, alert: o.Alert, recheck: o.Recheck, now: o.Now,
		entries: map[string]*entry{}, alerted: map[string]bool{}}
	if _, err := reg.get("", ""); err != nil {
		return nil, err
	}
	return &Renderer{reg: reg}, nil
}

// With returns a Renderer for theme (empty: none) and language (empty: en).
func (r *Renderer) With(theme, lang string) *Renderer {
	return &Renderer{reg: r.reg, theme: theme, lang: lang}
}

// Render executes page within the layout.
func (r *Renderer) Render(w io.Writer, page string, data any) error {
	e, err := r.reg.get(r.theme, r.lang)
	if err != nil {
		return err
	}
	t, ok := e.pages[page]
	if !ok {
		return fmt.Errorf("web: unknown page %q", page)
	}
	return t.ExecuteTemplate(w, "layout", data)
}

type registry struct {
	static fs.FS // NewRenderer: the only source

	base, custom fs.FS
	themes       *Themes
	alert        func(string, error)
	recheck      time.Duration
	now          func() time.Time

	mu      sync.Mutex
	entries map[string]*entry
	alerted map[string]bool
	amu     sync.Mutex // guards alerted

	cmu      sync.Mutex // guards the catalogs; taken after mu, never before
	catalogs map[string]map[string]string
	langs    []string
}

type entry struct {
	pages   map[string]*template.Template
	fp      string // fingerprint of what the pages were built from
	checked time.Time
}

func (g *registry) plain() fs.FS {
	if g.static != nil {
		return g.static
	}
	return &Overlay{Base: g.base, Custom: g.custom}
}

func (g *registry) notify(what string, err error) {
	g.amu.Lock()
	k := what + "|" + err.Error()
	seen := g.alerted[k]
	g.alerted[k] = true
	g.amu.Unlock()
	if !seen && g.alert != nil {
		g.alert(what, err)
	}
}

func (g *registry) get(theme, lang string) (*entry, error) {
	g.mu.Lock()
	defer g.mu.Unlock()
	if g.themes == nil {
		theme = ""
	}
	if !(&Renderer{reg: g}).HasLang(lang) {
		lang = defaultLang
	}
	key := theme + "|" + lang
	e := g.entries[key]
	now := g.now()
	if e != nil && (theme == "" || (g.recheck > 0 && now.Sub(e.checked) < g.recheck)) {
		return e, nil
	}
	var th *Theme
	fp := ""
	if theme != "" {
		var err error
		if th, err = g.themes.Load(theme); err != nil {
			g.notify(theme, err)
			th, fp = nil, "err:"+err.Error()
		} else {
			fp = th.Fingerprint
		}
	}
	if e != nil && e.fp == fp {
		e.checked = now
		return e, nil
	}
	var pages map[string]*template.Template
	if th != nil {
		var overlay fs.FS = &Overlay{Base: g.base, Theme: th.FS, Custom: g.custom}
		var err error
		if pages, err = buildPages(overlay, g.funcs("/theme/"+th.Name+"/theme.css?v="+th.Fingerprint, lang)); err != nil {
			g.notify(theme, fmt.Errorf("theme %s: %w", theme, err))
			pages = nil
		}
	}
	if pages == nil {
		var err error
		if pages, err = buildPages(g.plain(), g.funcs("", lang)); err != nil {
			return nil, err
		}
	}
	e = &entry{pages: pages, fp: fp, checked: now}
	g.entries[key] = e
	return e, nil
}

func (g *registry) funcs(themeCSS, lang string) template.FuncMap {
	return template.FuncMap{
		"themeCSS":   func() string { return themeCSS },
		"t":          func(key string, args ...any) string { return g.translate(lang, key, args...) },
		"lang":       func() string { return lang },
		"langs":      func() []string { return g.languages() },
		"langName":   func(code string) string { return langName(g, lang, code) },
		"currency":   func(code string) string { return g.currency(lang, code) },
		"redocDict":  func() string { return redocDict(g, lang) },
		"switchHref": switchHref,
	}
}

// langName is the label of a language code in lang: its lang.name.<code>
// message, or the upper-cased code when the catalogs have none — never the
// raw key.
func langName(g *registry, lang, code string) string {
	key := "lang.name." + code
	if name := g.translate(lang, key); name != key {
		return name
	}
	return strings.ToUpper(code)
}

// redocDict maps each English redoc.* message to its translation, so the
// docs page can hand the bundle a lookup table. It is empty for English (the
// bundle already speaks it).
func redocDict(g *registry, lang string) string {
	if lang == defaultLang {
		return ""
	}
	en := g.messages(defaultLang)
	out := map[string]string{}
	for k, v := range en {
		if strings.HasPrefix(k, "redoc.") {
			out[v] = g.translate(lang, k)
		}
	}
	if len(out) == 0 {
		return ""
	}
	b, err := json.Marshal(out)
	if err != nil {
		return ""
	}
	return string(b)
}

// switchHref rebuilds the raw query of the current page with lang=code set,
// so a language switch keeps every other parameter (a payment's t, a
// simulator's pa). The parse keeps whatever pairs it could read even when a
// sibling pair is malformed — dropping them would 404 the target page.
func switchHref(raw, code string) string {
	v, _ := url.ParseQuery(raw)
	if v == nil {
		v = url.Values{}
	}
	v.Set("lang", code)
	return "?" + v.Encode()
}

// buildPages parses templates/layout.html with every page of fsys.
func buildPages(fsys fs.FS, funcs template.FuncMap) (map[string]*template.Template, error) {
	layout, err := fs.ReadFile(fsys, "templates/layout.html")
	if err != nil {
		return nil, fmt.Errorf("web: layout: %w", err)
	}
	entries, err := fs.ReadDir(fsys, "templates")
	if err != nil {
		return nil, err
	}
	pages := map[string]*template.Template{}
	// Files starting with "_" are partials: their templates are available to
	// every page but they are not pages themselves.
	var partials []string
	for _, e := range entries {
		if n := e.Name(); !e.IsDir() && strings.HasSuffix(n, ".html") && strings.HasPrefix(n, "_") {
			b, err := fs.ReadFile(fsys, path.Join("templates", n))
			if err != nil {
				return nil, err
			}
			partials = append(partials, string(b))
		}
	}
	for _, e := range entries {
		n := e.Name()
		if e.IsDir() || !strings.HasSuffix(n, ".html") || n == "layout.html" || strings.HasPrefix(n, "_") {
			continue
		}
		body, err := fs.ReadFile(fsys, path.Join("templates", n))
		if err != nil {
			return nil, err
		}
		t, err := template.New("layout").Funcs(funcs).Parse(string(layout))
		for _, p := range partials {
			if err != nil {
				break
			}
			_, err = t.Parse(p)
		}
		if err == nil {
			_, err = t.Parse(string(body))
		}
		if err != nil {
			return nil, fmt.Errorf("web: parse %s: %w", n, err)
		}
		pages[strings.TrimSuffix(n, ".html")] = t
	}
	return pages, nil
}
