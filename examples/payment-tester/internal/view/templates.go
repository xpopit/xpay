package view

import (
	"bytes"
	"embed"
	"fmt"
	"html/template"
	"io"
	"sync"
)

//go:embed templates/*.html
var files embed.FS

var (
	once sync.Once
	root *template.Template
	err  error
)

func load() (*template.Template, error) {
	once.Do(func() {
		root, err = template.New("root").ParseFS(files, "templates/*.html")
	})
	return root, err
}

// Page is the data bag for HTML screens.
type Page struct {
	Title    string
	Error    string
	Flash    string
	Payment  any
	Payments any
	Form     any
	Return   any
	Body     template.HTML
}

// Render executes layout.html with an inner body template.
func Render(w io.Writer, bodyName string, data Page) error {
	t, e := load()
	if e != nil {
		return e
	}
	var buf bytes.Buffer
	if e = t.ExecuteTemplate(&buf, bodyName, data); e != nil {
		return fmt.Errorf("body %s: %w", bodyName, e)
	}
	data.Body = template.HTML(buf.String())
	return t.ExecuteTemplate(w, "layout.html", data)
}
