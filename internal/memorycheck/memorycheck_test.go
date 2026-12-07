// Package memorycheck validates the supplemental .memory/ layer against the
// owner brief record contract (brief §06/§09) — D-07/D-08/D-09 proof vehicle
// for MEM-01..MEM-08. Tests are read-only: a red test means the data or the
// policy drifted, never that an assertion should be weakened.
package memorycheck

import (
	"encoding/json"
	"os"
	"path/filepath"
	"regexp"
	"strings"
	"testing"
	"time"

	yaml "go.yaml.in/yaml/v3"
)

// memDir is the repo-relative path from internal/memorycheck/ to the memory
// layer under test (plan key_links pattern ../../.memory).
const memDir = "../../.memory"

// contractFields is the exact brief §06 flat 11-field record contract (D-08).
var contractFields = []string{
	"memory_id",
	"project_id",
	"memory_type",
	"content",
	"source_ref",
	"git_revision",
	"verification_status",
	"created_at",
	"updated_at",
	"scope",
	"supersedes",
}

// statusEnum is the closed brief §06 five-value status vocabulary (D-09).
var statusEnum = map[string]bool{
	"CANDIDATE":   true,
	"VERIFIED":    true,
	"STALE":       true,
	"SUPERSEDED":  true,
	"INVALIDATED": true,
}

// fileMemoryType maps each JSONL log to its closed memory_type value.
var fileMemoryType = map[string]string{
	"DECISIONS.jsonl":      "decision",
	"FACTS.jsonl":          "fact",
	"LESSONS.jsonl":        "lesson",
	"ERROR_INDEX.jsonl":    "error",
	"VERIFIED_CASES.jsonl": "verified_case",
}

// seededLogs must contain at least one record each; VERIFIED_CASES.jsonl may
// be empty but must exist (plan Task 1).
var seededLogs = []string{
	"DECISIONS.jsonl",
	"FACTS.jsonl",
	"LESSONS.jsonl",
	"ERROR_INDEX.jsonl",
}

var gitRevisionRe = regexp.MustCompile(`^[0-9a-f]{7}$`)

type record struct {
	line int
	data map[string]json.RawMessage
}

// readJSONL loads one .memory JSONL log. It fails the test if the file is
// missing or unparseable. Blank lines are skipped.
func readJSONL(t *testing.T, name string) []record {
	t.Helper()
	path := filepath.Join(memDir, name)
	b, err := os.ReadFile(path)
	if err != nil {
		t.Fatalf("%s: must exist and be readable: %v", path, err)
	}
	var out []record
	for i, raw := range strings.Split(string(b), "\n") {
		line := strings.TrimSpace(raw)
		if line == "" {
			continue
		}
		var data map[string]json.RawMessage
		if err := json.Unmarshal([]byte(line), &data); err != nil {
			t.Fatalf("%s line %d: invalid JSON: %v", path, i+1, err)
		}
		out = append(out, record{line: i + 1, data: data})
	}
	return out
}

func fieldString(t *testing.T, path string, rec record, field string) string {
	t.Helper()
	raw, ok := rec.data[field]
	if !ok {
		t.Fatalf("%s line %d: missing field %q", path, rec.line, field)
	}
	var s string
	if err := json.Unmarshal(raw, &s); err != nil {
		t.Fatalf("%s line %d: field %q is not a string: %v", path, rec.line, field, err)
	}
	return s
}

// TestJSONLRecords validates every record of all five .memory JSONL logs
// against the brief §06 11-field contract (D-08), the five-value status enum
// (D-09), and the D-03 revision rules. Proves MEM-01/03/04/07.
func TestJSONLRecords(t *testing.T) {
	for _, name := range []string{
		"DECISIONS.jsonl",
		"FACTS.jsonl",
		"LESSONS.jsonl",
		"ERROR_INDEX.jsonl",
		"VERIFIED_CASES.jsonl",
	} {
		name := name
		expectedType := fileMemoryType[name]
		t.Run(name, func(t *testing.T) {
			path := filepath.Join(memDir, name)
			recs := readJSONL(t, name)

			isSeeded := false
			for _, s := range seededLogs {
				if s == name {
					isSeeded = true
					break
				}
			}
			if isSeeded && len(recs) == 0 {
				t.Fatalf("%s: seeded log must contain at least one record", path)
			}

			seenIDs := map[string]bool{}
			for _, rec := range recs {
				// Exact 11-key set: missing or extra top-level keys fail.
				if len(rec.data) != len(contractFields) {
					t.Errorf("%s line %d: want exactly %d fields, got %d (keys: %v)",
						path, rec.line, len(contractFields), len(rec.data), sortedKeys(rec.data))
				}
				for _, f := range contractFields {
					if _, ok := rec.data[f]; !ok {
						t.Errorf("%s line %d: missing contract field %q", path, rec.line, f)
					}
				}

				memoryID := fieldString(t, path, rec, "memory_id")
				if memoryID == "" {
					t.Errorf("%s line %d: memory_id must be non-empty", path, rec.line)
				}
				if seenIDs[memoryID] {
					t.Errorf("%s line %d: duplicate memory_id %q within file", path, rec.line, memoryID)
				}
				seenIDs[memoryID] = true

				if projectID := fieldString(t, path, rec, "project_id"); projectID != "xpay" {
					t.Errorf("%s line %d: project_id = %q, want %q", path, rec.line, projectID, "xpay")
				}

				if mt := fieldString(t, path, rec, "memory_type"); mt != expectedType {
					t.Errorf("%s line %d: memory_type = %q, want %q for this file", path, rec.line, mt, expectedType)
				}

				if content := fieldString(t, path, rec, "content"); content == "" {
					t.Errorf("%s line %d: content must be non-empty", path, rec.line)
				}

				sourceRef := fieldString(t, path, rec, "source_ref")
				if sourceRef == "" {
					t.Errorf("%s line %d: source_ref must be non-empty", path, rec.line)
				} else if !strings.HasPrefix(sourceRef, ".planning/") {
					t.Errorf("%s line %d: source_ref = %q, want prefix %q", path, rec.line, sourceRef, ".planning/")
				}

				// D-03 revision rules: 7-char lowercase hex short hash or literal pre-git.
				rev := fieldString(t, path, rec, "git_revision")
				if rev != "pre-git" && !gitRevisionRe.MatchString(rev) {
					t.Errorf("%s line %d: git_revision = %q, want ^[0-9a-f]{7}$ or %q", path, rec.line, rev, "pre-git")
				}

				status := fieldString(t, path, rec, "verification_status")
				if !statusEnum[status] {
					t.Errorf("%s line %d: verification_status = %q, want one of %v", path, rec.line, status, enumList())
				}

				for _, tsField := range []string{"created_at", "updated_at"} {
					ts := fieldString(t, path, rec, tsField)
					if !strings.HasSuffix(ts, "Z") {
						t.Errorf("%s line %d: %s = %q, want UTC Z suffix", path, rec.line, tsField, ts)
						continue
					}
					if _, err := time.Parse(time.RFC3339, ts); err != nil {
						t.Errorf("%s line %d: %s = %q is not RFC3339: %v", path, rec.line, tsField, ts, err)
					}
				}

				if scope := fieldString(t, path, rec, "scope"); scope == "" {
					t.Errorf("%s line %d: scope must be non-empty", path, rec.line)
				}

				// supersedes decodes as JSON null or a non-empty string.
				rawSup, ok := rec.data["supersedes"]
				if !ok {
					t.Errorf("%s line %d: missing contract field \"supersedes\"", path, rec.line)
				} else if strings.TrimSpace(string(rawSup)) == "null" {
					// allowed
				} else {
					var sup string
					if err := json.Unmarshal(rawSup, &sup); err != nil {
						t.Errorf("%s line %d: supersedes must be null or a string: %v", path, rec.line, err)
					} else if sup == "" {
						t.Errorf("%s line %d: supersedes string must be non-empty when present", path, rec.line)
					}
				}
			}
		})
	}
}

func sortedKeys(m map[string]json.RawMessage) []string {
	keys := make([]string, 0, len(m))
	for k := range m {
		keys = append(keys, k)
	}
	// insertion order is fine for a diagnostic message; sort lightly
	for i := 0; i < len(keys); i++ {
		for j := i + 1; j < len(keys); j++ {
			if keys[j] < keys[i] {
				keys[i], keys[j] = keys[j], keys[i]
			}
		}
	}
	return keys
}

func enumList() []string {
	out := make([]string, 0, len(statusEnum))
	for k := range statusEnum {
		out = append(out, k)
	}
	return out
}

// ---------------------------------------------------------------------------
// context-policy.yaml (brief §09 + D-05) — TestContextPolicy
// ---------------------------------------------------------------------------

var policyTopLevelKeys = []string{
	"version", "runtime", "context", "retrieval", "qa", "task_classes", "workflow_rules",
}

var budgetKeys = map[string]int{
	"small_task":   4000,
	"bug_fix":      8000,
	"feature":      16000,
	"architecture": 32000,
	"refactoring":  48000,
	"full_audit":   64000,
}

var protectedClasses = []string{
	"mandatory_rules", "owner_decisions", "security_constraints", "business_invariants",
	"active_requirements", "acceptance_criteria", "failing_assertions", "active_task_state",
}

var taskClassKeys = []string{"research", "implement", "debug", "review", "qa", "checkpoint"}

var retrievalDepthList = []string{
	"requirements", "decisions", "symbol", "definition-reference", "dependency-graph",
	"change-impact", "exact-text", "semantic", "full-file",
}

var retrievalDepthVocab = func() map[string]bool {
	m := map[string]bool{}
	for _, d := range retrievalDepthList {
		m[d] = true
	}
	return m
}()

var checkpointFlags = []string{"before_compaction", "after_task", "after_verification", "before_session_end"}

func asMap(t *testing.T, where string, v any) map[string]any {
	t.Helper()
	m, ok := v.(map[string]any)
	if !ok {
		t.Fatalf("%s: want a mapping, got %T", where, v)
	}
	return m
}

func asList(t *testing.T, where string, v any) []any {
	t.Helper()
	l, ok := v.([]any)
	if !ok {
		t.Fatalf("%s: want a list, got %T", where, v)
	}
	return l
}

func asInt(t *testing.T, where string, v any) int {
	t.Helper()
	switch n := v.(type) {
	case int:
		return n
	case int64:
		return int(n)
	case float64:
		return int(n)
	default:
		t.Fatalf("%s: want a number, got %T (%v)", where, v, v)
		return 0
	}
}

// assertExactKeys fails unless m's key set equals want exactly (set equality,
// not subset) and reports missing/extra keys.
func assertExactKeys(t *testing.T, where string, got map[string]any, want []string) {
	t.Helper()
	wantSet := map[string]bool{}
	for _, k := range want {
		wantSet[k] = true
	}
	for k := range got {
		if !wantSet[k] {
			t.Errorf("%s: unexpected key %q (got %v, want %v)", where, k, mapKeys(got), want)
		}
	}
	for _, k := range want {
		if _, ok := got[k]; !ok {
			t.Errorf("%s: missing key %q (got %v, want %v)", where, k, mapKeys(got), want)
		}
	}
}

func mapKeys(m map[string]any) []string {
	out := make([]string, 0, len(m))
	for k := range m {
		out = append(out, k)
	}
	return out
}

// TestContextPolicy validates ../../.memory/context-policy.yaml against the
// brief §09 yaml shape plus D-05 task classes and the owner's 10 workflow
// rules (schema-drift gate). Proves MEM-05. Read-only: a red test means the
// policy file drifted, not that an assertion should be relaxed.
func TestContextPolicy(t *testing.T) {
	path := filepath.Join(memDir, "context-policy.yaml")
	b, err := os.ReadFile(path)
	if err != nil {
		t.Fatalf("%s: must exist and be readable: %v", path, err)
	}
	var doc map[string]any
	if err := yaml.Unmarshal(b, &doc); err != nil {
		t.Fatalf("%s: YAML parse error: %v", path, err)
	}
	assertExactKeys(t, path+" top-level", doc, policyTopLevelKeys)

	if v := asInt(t, path+" version", doc["version"]); v != 1 {
		t.Errorf("%s: version = %d, want 1", path, v)
	}

	ctx := asMap(t, path+" context", doc["context"])

	// Exact six budget values (brief §09).
	budgets := asMap(t, path+" context.budgets", ctx["budgets"])
	if len(budgets) != len(budgetKeys) {
		t.Errorf("%s context.budgets: got %v keys, want %v", path, mapKeys(budgets), mapKeysOf(budgetKeys))
	}
	for k, want := range budgetKeys {
		got, ok := budgets[k]
		if !ok {
			t.Errorf("%s context.budgets: missing key %q", path, k)
			continue
		}
		if n := asInt(t, path+" context.budgets."+k, got); n != want {
			t.Errorf("%s context.budgets.%s = %d, want %d", path, k, n, want)
		}
	}

	// Protected: the eight brief §09 classes, exactly.
	protected := asList(t, path+" context.protected", ctx["protected"])
	protectedSet := map[string]bool{}
	for _, entry := range protected {
		s, ok := entry.(string)
		if !ok {
			t.Fatalf("%s context.protected: entry %v is not a string", path, entry)
		}
		protectedSet[s] = true
	}
	for _, c := range protectedClasses {
		if !protectedSet[c] {
			t.Errorf("%s context.protected: missing class %q (got %v)", path, c, protected)
		}
	}
	if len(protected) != len(protectedClasses) {
		t.Errorf("%s context.protected: got %d entries, want exactly %d", path, len(protected), len(protectedClasses))
	}

	// Schema-drift gate: fixed_compression_ratio must decode to boolean false.
	compression := asMap(t, path+" context.compression", ctx["compression"])
	fixed, ok := compression["fixed_compression_ratio"].(bool)
	if !ok {
		t.Fatalf("%s context.compression.fixed_compression_ratio: want a boolean, got %T", path, compression["fixed_compression_ratio"])
	}
	if fixed {
		t.Errorf("%s context.compression.fixed_compression_ratio = true, want false (brief §09: budgets are soft targets)", path)
	}

	// Checkpoint: all four flags true.
	checkpoint := asMap(t, path+" context.checkpoint", ctx["checkpoint"])
	for _, f := range checkpointFlags {
		v, ok := checkpoint[f].(bool)
		if !ok || !v {
			t.Errorf("%s context.checkpoint.%s = %v, want true", path, f, checkpoint[f])
		}
	}

	// task_classes: exactly the six D-05 classes with per-class constraints.
	classes := asMap(t, path+" task_classes", doc["task_classes"])
	assertExactKeys(t, path+" task_classes", classes, taskClassKeys)
	for _, name := range taskClassKeys {
		cls, ok := classes[name]
		if !ok {
			continue // assertExactKeys already reported it
		}
		where := path + " task_classes." + name
		cm := asMap(t, where, cls)
		if bt := asInt(t, where+".budget_tokens", cm["budget_tokens"]); bt <= 0 {
			t.Errorf("%s.budget_tokens = %d, want > 0", where, bt)
		}

		mandatory := asList(t, where+".mandatory_load", cm["mandatory_load"])
		if len(mandatory) == 0 {
			t.Errorf("%s.mandatory_load must be non-empty", where)
		}
		for _, entry := range mandatory {
			p, ok := entry.(string)
			if !ok || p == "" {
				t.Errorf("%s.mandatory_load: entry %v must be a non-empty string", where, entry)
				continue
			}
			// Non-wildcard paths must exist relative to the repo root.
			if !strings.Contains(p, "*") {
				full := filepath.Join("..", "..", p)
				if _, err := os.Stat(full); err != nil {
					t.Errorf("%s.mandatory_load: %q does not exist (stat %s: %v)", where, p, full, err)
				}
			}
		}

		depths := asList(t, where+".retrieval_depth", cm["retrieval_depth"])
		if len(depths) == 0 {
			t.Errorf("%s.retrieval_depth must be non-empty", where)
		}
		for _, entry := range depths {
			d, ok := entry.(string)
			if !ok || d == "" {
				t.Errorf("%s.retrieval_depth: entry %v must be a non-empty string", where, entry)
				continue
			}
			if !retrievalDepthVocab[d] {
				t.Errorf("%s.retrieval_depth: %q not in closed vocabulary %v", where, d, retrievalDepthList)
			}
		}
	}

	// workflow_rules: the owner's 10-row context workflow table.
	rules := asList(t, path+" workflow_rules", doc["workflow_rules"])
	if len(rules) != 10 {
		t.Errorf("%s workflow_rules: got %d rules, want 10", path, len(rules))
	}
}

func mapKeysOf(m map[string]int) []string {
	out := make([]string, 0, len(m))
	for k := range m {
		out = append(out, k)
	}
	return out
}

// ---------------------------------------------------------------------------
// INDEX.json coverage — TestIndexCoverage
// ---------------------------------------------------------------------------

type indexDoc struct {
	Records []indexRecord `json:"records"`
}

type indexRecord struct {
	MemoryID           string `json:"memory_id"`
	File               string `json:"file"`
	MemoryType         string `json:"memory_type"`
	VerificationStatus string `json:"verification_status"`
}

type sourceRecord struct {
	memoryType         string
	verificationStatus string
}

// recordKey uniquely identifies a record: (log file basename, memory_id).
func recordKey(file, memoryID string) string {
	return file + "\x00" + memoryID
}

// allMemoryLogs lists every .memory JSONL catalogued by INDEX.json, sorted.
func allMemoryLogs() []string {
	names := make([]string, 0, len(fileMemoryType))
	for name := range fileMemoryType {
		names = append(names, name)
	}
	for i := 0; i < len(names); i++ {
		for j := i + 1; j < len(names); j++ {
			if names[j] < names[i] {
				names[i], names[j] = names[j], names[i]
			}
		}
	}
	return names
}

// TestIndexCoverage proves INDEX.json catalogs every memory record across all
// five JSONL logs: set equality in both directions plus per-entry
// memory_type/verification_status agreement with the source record.
// Proves MEM-08.
func TestIndexCoverage(t *testing.T) {
	// Build the (file, memory_id) set from the source logs.
	source := map[string]sourceRecord{}
	for _, name := range allMemoryLogs() {
		logPath := filepath.Join(memDir, name)
		for _, rec := range readJSONL(t, name) {
			memoryID := fieldString(t, logPath, rec, "memory_id")
			key := recordKey(name, memoryID)
			if _, dup := source[key]; dup {
				t.Fatalf("%s: duplicate (file, memory_id) %q", name, memoryID)
			}
			source[key] = sourceRecord{
				memoryType:         fieldString(t, logPath, rec, "memory_type"),
				verificationStatus: fieldString(t, logPath, rec, "verification_status"),
			}
		}
	}

	indexPath := filepath.Join(memDir, "INDEX.json")
	b, err := os.ReadFile(indexPath)
	if err != nil {
		t.Fatalf("%s: must exist and be readable: %v", indexPath, err)
	}
	var doc indexDoc
	if err := json.Unmarshal(b, &doc); err != nil {
		t.Fatalf("%s: invalid JSON: %v", indexPath, err)
	}

	seen := map[string]int{}
	for i, entry := range doc.Records {
		if entry.MemoryID == "" || entry.File == "" {
			t.Errorf("%s records[%d]: memory_id and file must both be non-empty", indexPath, i)
			continue
		}
		key := recordKey(entry.File, entry.MemoryID)
		if prev, dup := seen[key]; dup {
			t.Errorf("%s records[%d]: duplicate index entry for %s/%s (first at records[%d])",
				indexPath, i, entry.File, entry.MemoryID, prev)
		}
		seen[key] = i

		src, ok := source[key]
		if !ok {
			t.Errorf("%s records[%d]: index entry %s/%s has no source record in the JSONL logs (extra entry)",
				indexPath, i, entry.File, entry.MemoryID)
			continue
		}
		if entry.MemoryType != src.memoryType {
			t.Errorf("%s records[%d]: memory_type = %q, source record says %q",
				indexPath, i, entry.MemoryType, src.memoryType)
		}
		if entry.VerificationStatus != src.verificationStatus {
			t.Errorf("%s records[%d]: verification_status = %q, source record says %q",
				indexPath, i, entry.VerificationStatus, src.verificationStatus)
		}
	}

	// Reverse direction: every source record must appear in the index.
	for key := range source {
		if _, ok := seen[key]; !ok {
			parts := strings.Split(key, "\x00")
			t.Errorf("%s: missing index entry for %s/%s (record not catalogued)",
				indexPath, parts[0], parts[1])
		}
	}
	if len(doc.Records) != len(source) {
		t.Errorf("%s: got %d index records, want %d (source logs)", indexPath, len(doc.Records), len(source))
	}
}

// ---------------------------------------------------------------------------
// Secrets scan — TestNoSecrets (D-07 nine patterns, T-01-09)
// ---------------------------------------------------------------------------

// secretLiterals are the eight literal D-07 patterns; the ninth is the regexp
// below. These strings live only in this test file, never in .memory/.
var secretLiterals = []string{
	"sk-",
	"apikey_",
	"AKIA",
	"ghp_",
	"gho_",
	"xox",
	"Bearer",
	"password=",
}

var secretRe = regexp.MustCompile(`-----BEGIN .* PRIVATE KEY`)

// TestNoSecrets walks every regular file under ../../.memory/ (including
// INVARIANTS.md, context-policy.yaml, INDEX.json, and .gitkeep files) and
// fails on any of the nine D-07 credential patterns. Proves Phase 1 success
// criterion 5 (T-01-09).
func TestNoSecrets(t *testing.T) {
	hits := 0
	err := filepath.WalkDir(memDir, func(path string, d os.DirEntry, err error) error {
		if err != nil {
			return err
		}
		if d.IsDir() || !d.Type().IsRegular() {
			return nil
		}
		b, err := os.ReadFile(path)
		if err != nil {
			t.Errorf("%s: read failed: %v", path, err)
			return nil
		}
		for _, lit := range secretLiterals {
			if strings.Contains(string(b), lit) {
				hits++
				t.Errorf("%s: contains secret pattern %q", path, lit)
			}
		}
		if secretRe.Match(b) {
			hits++
			t.Errorf("%s: matches secret pattern %q", path, secretRe.String())
		}
		return nil
	})
	if err != nil {
		t.Fatalf("walk %s: %v", memDir, err)
	}
	if hits > 0 {
		t.Errorf("found %d secret-pattern hits under %s — Phase 1 success criterion 5 violated", hits, memDir)
	}
}
