package apidocs

import (
	"bytes"
	"encoding/json"
	"errors"
	"io/fs"
	"log/slog"
	"net/http"
	"strings"
	"sync"

	"github.com/xpopit/xpay/internal/look"
	"github.com/xpopit/xpay/internal/web"
	"github.com/xpopit/xpay/pkg/connector"
)

// Options configures the Handler.
type Options struct {
	Spec     []byte // the contents of docs/openapi.yaml
	Renderer *web.Renderer
	// Overlay, when set, holds i18n/{shard}-{lang}.json translations of Spec
	// (docs.OverlayFS in production). Nil means no translations.
	Overlay fs.FS
	// Settings, when set, gives the page the org's theme.
	Settings look.Settings
	Logger   *slog.Logger
}

// Handler serves the reference page and the raw spec.
type Handler struct {
	o    Options
	page Page
	// specByLang holds the translated spec for each language with a non-empty
	// overlay; languages missing here are served the raw bytes.
	specByLang map[string][]byte

	mu    sync.Mutex
	cache map[string][]byte // rendered page per theme and language
}

// NewHandler parses the spec once; a spec that does not parse is an error at
// startup, not a broken page later.
func NewHandler(o Options) (*Handler, error) {
	if o.Renderer == nil {
		return nil, errors.New("apidocs: a Renderer is required")
	}
	doc, err := Parse(o.Spec)
	if err != nil {
		return nil, err
	}
	overlays, err := LoadOverlays(o.Spec, o.Overlay)
	if err != nil {
		return nil, err
	}
	if o.Logger == nil {
		o.Logger = slog.Default()
	}
	page := doc.Page()
	page.CapabilityColumns, page.CapabilityRows = capabilityMatrix(connector.List())
	return &Handler{o: o, page: page, specByLang: overlays, cache: map[string][]byte{}}, nil
}

func secure(w http.ResponseWriter) {
	h := w.Header()
	h.Set("X-Content-Type-Options", "nosniff")
	h.Set("X-Frame-Options", "DENY")
	h.Set("Referrer-Policy", "same-origin")
	// style-src needs 'unsafe-inline' for Redoc's runtime styled-components
	// styles (without it the page renders blank); everything else keeps
	// default-src 'self'. External URLs in the bundle (logo, icons) stay blocked.
	h.Set("Content-Security-Policy", "default-src 'self'; style-src 'self' 'unsafe-inline'; frame-ancestors 'none'; base-uri 'none'")
	h.Set("Cache-Control", "public, max-age=300")
}

func readOnly(w http.ResponseWriter, r *http.Request) bool {
	if r.Method == http.MethodGet || r.Method == http.MethodHead {
		return true
	}
	w.Header().Set("Allow", "GET, HEAD")
	http.Error(w, "method not allowed", http.StatusMethodNotAllowed)
	return false
}

// Page serves GET /docs.
func (h *Handler) Page(w http.ResponseWriter, r *http.Request) {
	if !readOnly(w, r) {
		return
	}
	theme := "default"
	if h.o.Settings != nil {
		theme = look.Dashboard(r.Context(), h.o.Settings)
	}
	// The language comes from ?lang= through the same allow-list the rest of
	// the app uses; anything else renders in English. The cache is keyed by
	// theme and language so each variant is built once.
	lang := r.URL.Query().Get("lang")
	if !h.o.Renderer.HasLang(lang) {
		lang = "en"
	}
	key := theme + "|" + lang
	h.mu.Lock()
	body, ok := h.cache[key]
	if !ok {
		page := h.page
		page.RedocDict = h.redocDict(lang)
		var buf bytes.Buffer
		if err := h.o.Renderer.With(theme, lang).Render(&buf, "docs", page); err != nil {
			h.mu.Unlock()
			h.o.Logger.Error("apidocs: render", "err", err)
			http.Error(w, "internal error", http.StatusInternalServerError)
			return
		}
		body = buf.Bytes()
		h.cache[key] = body
	}
	h.mu.Unlock()
	secure(w)
	w.Header().Set("Content-Type", "text/html; charset=utf-8")
	if r.Method != http.MethodHead {
		_, _ = w.Write(body)
	}
}

// Raw serves GET /docs/openapi.yaml.
func (h *Handler) Raw(w http.ResponseWriter, r *http.Request) {
	if !readOnly(w, r) {
		return
	}
	secure(w)
	w.Header().Set("Content-Type", "application/yaml; charset=utf-8")
	if r.Method != http.MethodHead {
		_, _ = w.Write(h.specFor(r))
	}
}

// specFor is the spec in the request's language: the translated document when
// an overlay for an installed language exists, the embedded bytes otherwise
// (byte-identical for English, unknown or overlay-less languages).
func (h *Handler) specFor(r *http.Request) []byte {
	lang := r.URL.Query().Get("lang")
	if h.o.Renderer.HasLang(lang) {
		if b, ok := h.specByLang[lang]; ok {
			return b
		}
	}
	return h.o.Spec
}

// redocDict is the {English: translated} JSON map of every redoc.* label for
// lang, which docs-lang.js applies to Redoc's rendered text. It is empty for
// English (the bundle already speaks it) and for languages without a catalog.
func (h *Handler) redocDict(lang string) string {
	if lang == defaultLang || !h.o.Renderer.HasLang(lang) {
		return ""
	}
	raw, err := fs.ReadFile(web.Embedded(), "i18n/"+defaultLang+".json")
	if err != nil {
		return ""
	}
	var cat map[string]string
	if err := json.Unmarshal(raw, &cat); err != nil {
		return ""
	}
	out := make(map[string]string, len(cat))
	for key, en := range cat {
		if strings.HasPrefix(key, "redoc.") {
			out[en] = h.o.Renderer.T(lang, key)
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

const defaultLang = "en"
