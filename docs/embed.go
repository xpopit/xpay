// Package docs embeds the machine-readable API description that the hub
// serves at /docs/openapi.yaml and renders at /docs.
package docs

import "embed"

// OpenAPI is docs/openapi.yaml.
//
//go:embed openapi.yaml
var OpenAPI []byte

// OverlayFS holds i18n/{shard}-{lang}.json, the per-language translations of
// OpenAPI applied by apidocs.LoadOverlays (RFC 6901 pointers to strings).
//
//go:embed i18n
var OverlayFS embed.FS
