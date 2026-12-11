package apidocs

import (
	"encoding/json"
	"errors"
	"fmt"
	"io/fs"
	"path"
	"regexp"
	"sort"
	"strconv"
	"strings"

	"go.yaml.in/yaml/v3"
)

// Translation overlays live in docs/i18n/{shard}-{lang}.json: one flat JSON
// object per shard per language mapping an RFC 6901 JSON Pointer to the
// translated string it replaces. The shards are read from an fs.FS (the
// embedded docs/i18n in production); a nil FS means no overlays. A language
// whose files are all empty is left out of the result so the raw spec is
// served for it byte for byte.

// overlayShards are the file groups under i18n/ (docs specShards).
var overlayShards = map[string]bool{"core": true, "subs": true, "billing": true}

var overlayLangRE = regexp.MustCompile(`^[a-z]{2,3}$`)

// LoadOverlays reads every {shard}-{lang}.json under fsys/i18n and returns,
// per language, the raw spec with each pointer replaced by its translation.
// A bad file name, invalid JSON, a pointer repeated across shards, or a
// pointer that does not address an existing string is an error: the spec is
// trusted content, so a broken overlay fails at startup like a broken spec.
func LoadOverlays(spec []byte, fsys fs.FS) (map[string][]byte, error) {
	out := map[string][]byte{}
	if fsys == nil {
		return out, nil
	}
	entries, err := fs.ReadDir(fsys, "i18n")
	if err != nil {
		if errors.Is(err, fs.ErrNotExist) {
			return out, nil
		}
		return nil, fmt.Errorf("apidocs: overlay: %w", err)
	}
	names := make([]string, 0, len(entries))
	for _, e := range entries {
		names = append(names, e.Name())
	}
	sort.Strings(names)

	byLang := map[string]map[string]string{}  // lang -> pointer -> translation
	shardOf := map[string]map[string]string{} // lang -> pointer -> shard that set it
	for _, name := range names {
		shard, lang, ok := splitOverlayName(name)
		if !ok {
			return nil, fmt.Errorf("apidocs: overlay file %q does not match {shard}-{lang}.json", name)
		}
		raw, err := fs.ReadFile(fsys, path.Join("i18n", name))
		if err != nil {
			return nil, fmt.Errorf("apidocs: overlay %s: %w", name, err)
		}
		var m map[string]string
		if err := json.Unmarshal(raw, &m); err != nil {
			return nil, fmt.Errorf("apidocs: overlay %s: %w", name, err)
		}
		if byLang[lang] == nil {
			byLang[lang] = map[string]string{}
			shardOf[lang] = map[string]string{}
		}
		for _, p := range sortedStringKeys(m) {
			if prev := shardOf[lang][p]; prev != "" {
				return nil, fmt.Errorf("apidocs: overlay %s: pointer %s is already set by shard %s", name, p, prev)
			}
			shardOf[lang][p] = shard
			byLang[lang][p] = m[p]
		}
	}
	langs := make([]string, 0, len(byLang))
	for l := range byLang {
		langs = append(langs, l)
	}
	sort.Strings(langs)
	for _, lang := range langs {
		if len(byLang[lang]) == 0 {
			continue // every shard for this language is empty: serve the raw spec
		}
		translated, err := applyOverlay(spec, byLang[lang])
		if err != nil {
			return nil, fmt.Errorf("apidocs: overlay %s: %w", lang, err)
		}
		out[lang] = translated
	}
	return out, nil
}

// splitOverlayName splits "core-th.json" into ("core", "th").
func splitOverlayName(name string) (shard, lang string, ok bool) {
	base, found := strings.CutSuffix(name, ".json")
	if !found {
		return "", "", false
	}
	shard, lang, found = strings.Cut(base, "-")
	if !found || !overlayShards[shard] || !overlayLangRE.MatchString(lang) {
		return "", "", false
	}
	return shard, lang, true
}

// applyOverlay returns spec with every pointer in tr set to its translation.
// The document is re-marshalled; languages without overlays never get here,
// so the raw bytes stay untouched for them.
func applyOverlay(spec []byte, tr map[string]string) ([]byte, error) {
	var doc yaml.Node
	if err := yaml.Unmarshal(spec, &doc); err != nil {
		return nil, err
	}
	for _, p := range sortedStringKeys(tr) {
		n, err := resolvePointer(&doc, p)
		if err != nil {
			return nil, err
		}
		if n.Kind != yaml.ScalarNode || n.Tag != "!!str" {
			return nil, fmt.Errorf("pointer %s does not address a string", p)
		}
		n.Value = tr[p]
	}
	return yaml.Marshal(&doc)
}

// resolvePointer follows RFC 6901 through the YAML tree: a segment is a key
// name for a mapping and a base-10 index for a sequence. Segments are
// unescaped (~1 -> "/", then "~0" -> "~"), and a non-numeric index, an
// out-of-range index, an unknown key, or a path through a scalar is an error.
func resolvePointer(doc *yaml.Node, pointer string) (*yaml.Node, error) {
	if pointer == "" || pointer[0] != '/' {
		return nil, fmt.Errorf("pointer %q must start with /", pointer)
	}
	cur := doc
	if cur.Kind == yaml.DocumentNode {
		if len(cur.Content) == 0 {
			return nil, fmt.Errorf("pointer %q: empty document", pointer)
		}
		cur = cur.Content[0]
	}
	for _, seg := range strings.Split(pointer[1:], "/") {
		seg = strings.ReplaceAll(strings.ReplaceAll(seg, "~1", "/"), "~0", "~")
		switch cur.Kind {
		case yaml.MappingNode:
			next := (*yaml.Node)(nil)
			for i := 0; i+1 < len(cur.Content); i += 2 {
				if cur.Content[i].Value == seg {
					next = cur.Content[i+1]
					break
				}
			}
			if next == nil {
				return nil, fmt.Errorf("pointer %q: no key %q", pointer, seg)
			}
			cur = next
		case yaml.SequenceNode:
			idx, err := strconv.Atoi(seg)
			if err != nil {
				return nil, fmt.Errorf("pointer %q: segment %q is not an array index", pointer, seg)
			}
			if idx < 0 || idx >= len(cur.Content) {
				return nil, fmt.Errorf("pointer %q: index %d is out of range", pointer, idx)
			}
			cur = cur.Content[idx]
		default:
			return nil, fmt.Errorf("pointer %q: cannot descend into %s at %q", pointer, kindName(cur.Kind), seg)
		}
	}
	return cur, nil
}

func kindName(k yaml.Kind) string {
	switch k {
	case yaml.ScalarNode:
		return "a scalar"
	case yaml.AliasNode:
		return "an alias"
	case yaml.MappingNode:
		return "a mapping"
	case yaml.SequenceNode:
		return "a sequence"
	}
	return "a node"
}

func sortedStringKeys(m map[string]string) []string {
	keys := make([]string, 0, len(m))
	for k := range m {
		keys = append(keys, k)
	}
	sort.Strings(keys)
	return keys
}
