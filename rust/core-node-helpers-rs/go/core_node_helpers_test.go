// Integration coverage for the generated cgo wrapper: every exported function
// is exercised through real FFI calls into the built Rust library, and the
// results are checked against the Go oracle's expected behavior for the
// lifecycle probes and the stop-context edge cases recorded in cases.jsonl.
package core_node_helpers

import (
	"encoding/json"
	"os"
	"strings"
	"testing"
)

func TestLifecycleCancelledFlat(t *testing.T) {
	if !LifecycleCancelledFlat() {
		t.Fatal("derived context should be cancelled after lifecycle stop")
	}
}

func expectJSON(t *testing.T, got string, want map[string]interface{}) {
	t.Helper()
	var decoded map[string]interface{}
	if err := json.Unmarshal([]byte(got), &decoded); err != nil {
		t.Fatalf("result is not valid JSON: %v; raw: %q", err, got)
	}
	if len(decoded) != len(want) {
		t.Fatalf("field count mismatch: got %d keys (%v), want %d (%v)", len(decoded), decoded, len(want), want)
	}
	for k, v := range want {
		if decoded[k] != v {
			t.Fatalf("key %q: got %v, want %v (full result: %s)", k, decoded[k], v, got)
		}
	}
}

func TestLifecycleCtxFullFlat(t *testing.T) {
	expectJSON(t, LifecycleCtxFullFlat(), map[string]interface{}{
		"derived_open_before_start":    true,
		"start_error":                  "",
		"derived_open_after_start":     true,
		"stop_error":                   "",
		"derived_cancelled_after_stop": true,
		"err_after_stop":               "context canceled",
		"second_stop_error":            "",
	})
}

func TestLifecycleCtxNilParentFlat(t *testing.T) {
	expectJSON(t, LifecycleCtxNilParentFlat(), map[string]interface{}{
		"panic_text":       "cannot create context from nil parent",
		"returned_non_nil": false,
	})
}

func TestLifecycleCtxParentCancelFlat(t *testing.T) {
	expectJSON(t, LifecycleCtxParentCancelFlat(), map[string]interface{}{
		"start_error":                           "",
		"derived_cancelled_after_parent_cancel": true,
		"err_after_parent_cancel":               "context canceled",
		"stop_error":                            "",
		"derived_cancelled_after_stop":          true,
	})
}

func TestLifecycleCtxValuesFlat(t *testing.T) {
	expectJSON(t, LifecycleCtxValuesFlat(), map[string]interface{}{
		"metrics_done_nil":             true,
		"metrics_err_nil":              true,
		"metrics_value_a":              "alpha",
		"derived_value_a":              "alpha",
		"derived_missing_nil":          true,
		"start_error":                  "",
		"stop_error":                   "",
		"derived_cancelled_after_stop": true,
	})
}

func TestLifecycleCtxHookOrderFlat(t *testing.T) {
	expectJSON(t, LifecycleCtxHookOrderFlat(), map[string]interface{}{
		"start_error":                   "",
		"stop_error":                    "",
		"order":                         "BA",
		"on_start_count":                float64(1),
		"observer_a_saw_cancelled":      true,
		"observer_b_saw_cancelled":      false,
		"derived1_cancelled_after_stop": true,
		"derived2_cancelled_after_stop": true,
	})
}

func TestLifecycleCtxUnstartedStopFlat(t *testing.T) {
	expectJSON(t, LifecycleCtxUnstartedStopFlat(), map[string]interface{}{
		"stop_error":        "",
		"derived_cancelled": false,
	})
}

func TestLifecycleCtxStopContextFlat(t *testing.T) {
	cases := []struct {
		name      string
		spec      string
		want      map[string]interface{}
		wantError string
	}{
		{"empty", `{"stop_context": ""}`, map[string]interface{}{"stop_error": "", "derived_cancelled": true}, ""},
		{"background", `{"stop_context": "background"}`, map[string]interface{}{"stop_error": "", "derived_cancelled": true}, ""},
		{"missing field", `{}`, map[string]interface{}{"stop_error": "", "derived_cancelled": true}, ""},
		{"null", `{"stop_context": null}`, map[string]interface{}{"stop_error": "", "derived_cancelled": true}, ""},
		{"cancelled", `{"stop_context": "cancelled"}`, map[string]interface{}{"stop_error": "context canceled", "derived_cancelled": false}, ""},
		{"nil context", `{"stop_context": "nil"}`, map[string]interface{}{"stop_error": "called OnStop with nil context", "derived_cancelled": false}, ""},
		{"unknown", `{"stop_context": "unknown"}`, nil, `unknown stop_context "unknown"`},
		{"nul byte", `{"stop_context": "\u0000"}`, nil, `unknown stop_context "\x00"`},
		{"unicode", `{"stop_context": "t\u00e9st"}`, nil, `unknown stop_context "tést"`},
		{"number field", `{"stop_context": 1}`, nil, "json: cannot unmarshal number into Go struct field stopContextSpec.stop_context of type string"},
		{"array field", `{"stop_context": []}`, nil, "json: cannot unmarshal array into Go struct field stopContextSpec.stop_context of type string"},
		{"string root", `"x"`, nil, "json: cannot unmarshal string into Go value of type core_node_helpers.stopContextSpec"},
		{"array root", `[]`, nil, "json: cannot unmarshal array into Go value of type core_node_helpers.stopContextSpec"},
		{"malformed", "emoji", nil, "invalid character 'e' looking for beginning of value"},
		{"eof", "", nil, "unexpected end of JSON input"},
		{"bad object key", `{1}`, nil, "invalid character '1' looking for beginning of object key string"},
	}
	for _, tc := range cases {
		t.Run(tc.name, func(t *testing.T) {
			got, err := LifecycleCtxStopContextFlat(tc.spec)
			if tc.wantError != "" {
				if err == nil {
					t.Fatalf("expected error %q, got result %q", tc.wantError, got)
				}
				if err.Error() != tc.wantError {
					t.Fatalf("error mismatch:\n got: %q\nwant: %q", err.Error(), tc.wantError)
				}
				return
			}
			if err != nil {
				t.Fatalf("unexpected error: %v", err)
			}
			expectJSON(t, got, tc.want)
		})
	}
}

// TestRecordedCases replays every recorded oracle case through the wrapper so
// the Go-side integration coverage matches the 248-case parity corpus.
func TestRecordedCases(t *testing.T) {
	data, err := os.ReadFile("../cases.jsonl")
	if err != nil {
		t.Skip("cases.jsonl not found next to crate; skipping parity replay")
	}
	total := 0
	totalOK := 0
	for _, line := range strings.Split(strings.TrimSpace(string(data)), "\n") {
		var rec struct {
			Fn    string          `json:"fn"`
			Args  json.RawMessage `json:"args"`
			OK    json.RawMessage `json:"ok"`
			Error string          `json:"error"`
		}
		if err := json.Unmarshal([]byte(line), &rec); err != nil {
			t.Fatalf("malformed case line: %v", err)
		}
		total++
		var args []string
		if len(rec.Args) > 0 {
			if err := json.Unmarshal(rec.Args, &args); err != nil {
				t.Fatalf("case args not a string list: %v", err)
			}
		}
		var got string
		var gotErr error
		switch rec.Fn {
		case "LifecycleCancelledFlat":
			gotBool := LifecycleCancelledFlat()
			var wantBool bool
			if err := json.Unmarshal(rec.OK, &wantBool); err != nil {
				t.Fatalf("case ok not a bool: %v", err)
			}
			if gotBool != wantBool {
				t.Fatalf("case %s: expected %v, got %v", rec.Fn, wantBool, gotBool)
			}
			totalOK++
			continue
		case "LifecycleCtxFullFlat":
			got = LifecycleCtxFullFlat()
		case "LifecycleCtxNilParentFlat":
			got = LifecycleCtxNilParentFlat()
		case "LifecycleCtxParentCancelFlat":
			got = LifecycleCtxParentCancelFlat()
		case "LifecycleCtxValuesFlat":
			got = LifecycleCtxValuesFlat()
		case "LifecycleCtxHookOrderFlat":
			got = LifecycleCtxHookOrderFlat()
		case "LifecycleCtxUnstartedStopFlat":
			got = LifecycleCtxUnstartedStopFlat()
		case "LifecycleCtxStopContextFlat":
			got, gotErr = LifecycleCtxStopContextFlat(args[0])
		default:
			t.Fatalf("unexpected recorded fn %q", rec.Fn)
		}
		if rec.Error != "" {
			if gotErr == nil || gotErr.Error() != rec.Error {
				t.Fatalf("case %s: expected error %q, got (%q, %v)", rec.Fn, rec.Error, got, gotErr)
			}
			totalOK++
			continue
		}
		var want string
		if err := json.Unmarshal(rec.OK, &want); err != nil {
			t.Fatalf("case ok not a string: %v", err)
		}
		if gotErr != nil || got != want {
			t.Fatalf("case %s: expected %q, got (%q, %v)", rec.Fn, want, got, gotErr)
		}
		totalOK++
	}
	if total != 248 || totalOK != 248 {
		t.Fatalf("expected 248 replayed cases, total=%d matched=%d", total, totalOK)
	}
}
