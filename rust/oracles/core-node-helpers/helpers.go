// Full-behavior test adapter for core/node/helpers.
//
// The production package exports one function, LifecycleCtx, plus the named
// context type MetricsCtx. Neither context.Context nor fx.Lifecycle can cross
// the FFI boundary, so this adapter flattens them: every probe builds real Go
// contexts and fx test lifecycles, invokes the production helpers package,
// and reports the observable outcome as scalars and JSON records. Panics are
// recovered and flattened into scalar results, and failure paths on the stop
// context are injected to observe fx's per-hook context checks.
package core_node_helpers

import (
	"context"
	"encoding/json"
	"fmt"
	"strings"

	helpers "github.com/ipfs/kubo/core/node/helpers"
	"go.uber.org/fx"
	"go.uber.org/fx/fxtest"
)

// quietTB satisfies fxtest.TB and never fails: lifecycle errors are returned
// to the caller so the adapter can observe them.
type quietTB struct{}

func (quietTB) Logf(string, ...interface{})   {}
func (quietTB) Errorf(string, ...interface{}) {}
func (quietTB) FailNow()                      {}

// errorString renders an error the way the JSON records carry it.
func errorString(err error) string {
	if err == nil {
		return ""
	}
	return err.Error()
}

// isDone reports whether a context's Done channel is already closed.
func isDone(ctx context.Context) bool {
	select {
	case <-ctx.Done():
		return true
	default:
		return false
	}
}

// marshal renders a result record exactly like the production encoding/json.
func marshal(v any) (string, error) {
	payload, err := json.Marshal(v)
	if err != nil {
		return "", err
	}
	return string(payload), nil
}

// mustMarshal renders a fixed result record. json.Marshal cannot fail for the
// flat scalar structs above: every field is a bool, string, or int with no
// unsupported types, so this simply unwraps the never-failing error.
func mustMarshal(v any) string {
	payload, err := marshal(v)
	if err != nil {
		panic(fmt.Sprintf("marshal fixed record: %v", err))
	}
	return payload
}

// LifecycleCancelledFlat invokes LifecycleCtx and runs the registered OnStop
// hooks. It returns whether the derived context is canceled.
func LifecycleCancelledFlat() bool {
	parent := context.Background()
	cancelled := false
	var derived context.Context
	app := fx.New(
		fx.Invoke(func(lc fx.Lifecycle) {
			// OnStop hooks run in reverse registration order. Register the
			// observer first so LifecycleCtx's cancellation hook runs before it.
			lc.Append(fx.Hook{OnStop: func(_ context.Context) error {
				select {
				case <-derived.Done():
					cancelled = true
				default:
				}
				return nil
			}})
			derived = helpers.LifecycleCtx(helpers.MetricsCtx(parent), lc)
		}),
	)
	if err := app.Start(context.Background()); err != nil {
		return false
	}
	if err := app.Stop(context.Background()); err != nil {
		return false
	}
	return cancelled
}

type lifecycleFullResult struct {
	DerivedOpenBeforeStart    bool   `json:"derived_open_before_start"`
	StartError                string `json:"start_error"`
	DerivedOpenAfterStart     bool   `json:"derived_open_after_start"`
	StopError                 string `json:"stop_error"`
	DerivedCancelledAfterStop bool   `json:"derived_cancelled_after_stop"`
	ErrAfterStop              string `json:"err_after_stop"`
	SecondStopError           string `json:"second_stop_error"`
}

// LifecycleCtxFullFlat runs the complete happy path: a Background parent is
// wrapped in MetricsCtx, derived through LifecycleCtx on a started fxtest
// lifecycle, then stopped. It also probes a second Stop, which fx accepts as
// a no-op.
func LifecycleCtxFullFlat() string {
	mctx := helpers.MetricsCtx(context.Background())
	lc := fxtest.NewLifecycle(quietTB{})
	derived := helpers.LifecycleCtx(mctx, lc)
	result := lifecycleFullResult{
		DerivedOpenBeforeStart: !isDone(derived),
	}
	result.StartError = errorString(lc.Start(context.Background()))
	result.DerivedOpenAfterStart = !isDone(derived)
	result.StopError = errorString(lc.Stop(context.Background()))
	result.DerivedCancelledAfterStop = isDone(derived)
	result.ErrAfterStop = errorString(derived.Err())
	result.SecondStopError = errorString(lc.Stop(context.Background()))
	return mustMarshal(result)
}

type nilParentResult struct {
	PanicText      string `json:"panic_text"`
	ReturnedNonNil bool   `json:"returned_non_nil"`
}

// LifecycleCtxNilParentFlat feeds a nil MetricsCtx to LifecycleCtx. Go's
// context.WithCancel panics on a nil parent; the panic is recovered and
// flattened into scalar text.
func LifecycleCtxNilParentFlat() string {
	result := nilParentResult{}
	func() {
		defer func() {
			if r := recover(); r != nil {
				result.PanicText = fmt.Sprint(r)
			}
		}()
		lc := fxtest.NewLifecycle(quietTB{})
		var mctx helpers.MetricsCtx // nil
		derived := helpers.LifecycleCtx(mctx, lc)
		result.ReturnedNonNil = derived != nil
	}()
	return mustMarshal(result)
}

type parentCancelResult struct {
	StartError                        string `json:"start_error"`
	DerivedCancelledAfterParentCancel bool   `json:"derived_cancelled_after_parent_cancel"`
	ErrAfterParentCancel              string `json:"err_after_parent_cancel"`
	StopError                         string `json:"stop_error"`
	DerivedCancelledAfterStop         bool   `json:"derived_cancelled_after_stop"`
}

// LifecycleCtxParentCancelFlat cancels the parent MetricsCtx after Start.
// context.WithCancel propagates the parent's cancellation to the derived
// context synchronously, before the lifecycle stop hook runs.
func LifecycleCtxParentCancelFlat() string {
	parent, cancelParent := context.WithCancel(context.Background())
	mctx := helpers.MetricsCtx(parent)
	lc := fxtest.NewLifecycle(quietTB{})
	derived := helpers.LifecycleCtx(mctx, lc)
	result := parentCancelResult{}
	result.StartError = errorString(lc.Start(context.Background()))
	cancelParent()
	result.DerivedCancelledAfterParentCancel = isDone(derived)
	result.ErrAfterParentCancel = errorString(derived.Err())
	result.StopError = errorString(lc.Stop(context.Background()))
	result.DerivedCancelledAfterStop = isDone(derived)
	return mustMarshal(result)
}

type ctxKey struct{ key string }

type valuesResult struct {
	MetricsDoneNil            bool   `json:"metrics_done_nil"`
	MetricsErrNil             bool   `json:"metrics_err_nil"`
	MetricsValueA             string `json:"metrics_value_a"`
	DerivedValueA             string `json:"derived_value_a"`
	DerivedMissingNil         bool   `json:"derived_missing_nil"`
	StartError                string `json:"start_error"`
	StopError                 string `json:"stop_error"`
	DerivedCancelledAfterStop bool   `json:"derived_cancelled_after_stop"`
}

// LifecycleCtxValuesFlat wraps a value-carrying parent in MetricsCtx and
// checks that the derived context still resolves the parent's values while
// missing keys resolve to nil.
func LifecycleCtxValuesFlat() string {
	keyA := ctxKey{"a"}
	keyMissing := ctxKey{"missing"}
	parent := context.WithValue(context.Background(), keyA, "alpha")
	mctx := helpers.MetricsCtx(parent)
	lc := fxtest.NewLifecycle(quietTB{})
	derived := helpers.LifecycleCtx(mctx, lc)
	result := valuesResult{
		MetricsDoneNil: mctx.Done() == nil,
		MetricsErrNil:  mctx.Err() == nil,
	}
	if v, ok := mctx.Value(keyA).(string); ok {
		result.MetricsValueA = v
	}
	if v, ok := derived.Value(keyA).(string); ok {
		result.DerivedValueA = v
	}
	result.DerivedMissingNil = derived.Value(keyMissing) == nil
	result.StartError = errorString(lc.Start(context.Background()))
	result.StopError = errorString(lc.Stop(context.Background()))
	result.DerivedCancelledAfterStop = isDone(derived)
	return mustMarshal(result)
}

type hookOrderResult struct {
	StartError                 string `json:"start_error"`
	StopError                  string `json:"stop_error"`
	Order                      string `json:"order"`
	OnStartCount               int    `json:"on_start_count"`
	ObserverASawCancelled      bool   `json:"observer_a_saw_cancelled"`
	ObserverBSawCancelled      bool   `json:"observer_b_saw_cancelled"`
	Derived1CancelledAfterStop bool   `json:"derived1_cancelled_after_stop"`
	Derived2CancelledAfterStop bool   `json:"derived2_cancelled_after_stop"`
}

// LifecycleCtxHookOrderFlat registers observer hooks before and after two
// LifecycleCtx derivations on one lifecycle. fx runs OnStop hooks in reverse
// registration order, so the observer registered after a derivation sees it
// still open while the one registered before sees it already canceled.
func LifecycleCtxHookOrderFlat() string {
	mctx := helpers.MetricsCtx(context.Background())
	lc := fxtest.NewLifecycle(quietTB{})
	var order strings.Builder
	onStartCount := 0
	var derived1, derived2 context.Context
	sawA, sawB := false, false
	// Observer A is registered before the first LifecycleCtx call, so its
	// OnStop runs after the cancellation hook (reverse order).
	lc.Append(fx.Hook{
		OnStart: func(context.Context) error { onStartCount++; return nil },
		OnStop: func(context.Context) error {
			order.WriteString("A")
			sawA = isDone(derived1)
			return nil
		},
	})
	derived1 = helpers.LifecycleCtx(mctx, lc)
	// Observer B is registered after the first LifecycleCtx call, so its
	// OnStop runs before the cancellation hook.
	lc.Append(fx.Hook{OnStop: func(context.Context) error {
		order.WriteString("B")
		sawB = isDone(derived1)
		return nil
	}})
	derived2 = helpers.LifecycleCtx(mctx, lc)
	result := hookOrderResult{}
	result.StartError = errorString(lc.Start(context.Background()))
	result.StopError = errorString(lc.Stop(context.Background()))
	result.Order = order.String()
	result.OnStartCount = onStartCount
	result.ObserverASawCancelled = sawA
	result.ObserverBSawCancelled = sawB
	result.Derived1CancelledAfterStop = isDone(derived1)
	result.Derived2CancelledAfterStop = isDone(derived2)
	return mustMarshal(result)
}

type unstartedStopResult struct {
	StopError        string `json:"stop_error"`
	DerivedCancelled bool   `json:"derived_cancelled"`
}

// LifecycleCtxUnstartedStopFlat stops a lifecycle that was never started:
// fx accepts the stop as a no-op and LifecycleCtx's hook never runs.
func LifecycleCtxUnstartedStopFlat() string {
	lc := fxtest.NewLifecycle(quietTB{})
	derived := helpers.LifecycleCtx(helpers.MetricsCtx(context.Background()), lc)
	result := unstartedStopResult{
		StopError:        errorString(lc.Stop(context.Background())),
		DerivedCancelled: isDone(derived),
	}
	return mustMarshal(result)
}

type stopContextSpec struct {
	StopContext string `json:"stop_context"`
}

type stopContextResult struct {
	StopError        string `json:"stop_error"`
	DerivedCancelled bool   `json:"derived_cancelled"`
}

// LifecycleCtxStopContextFlat runs a started lifecycle's Stop with an
// injected stop context: "background", "cancelled" or "nil". A nil context
// fails before any hook runs; a pre-canceled context aborts the hook loop at
// fx's per-iteration context check, so LifecycleCtx's cancellation hook never
// fires.
func LifecycleCtxStopContextFlat(specJSON string) (string, error) {
	var spec stopContextSpec
	if err := json.Unmarshal([]byte(specJSON), &spec); err != nil {
		return "", err
	}
	mctx := helpers.MetricsCtx(context.Background())
	lc := fxtest.NewLifecycle(quietTB{})
	derived := helpers.LifecycleCtx(mctx, lc)
	if err := lc.Start(context.Background()); err != nil {
		return "", err
	}
	var stopCtx context.Context
	switch spec.StopContext {
	case "", "background":
		stopCtx = context.Background()
	case "cancelled":
		c, cancel := context.WithCancel(context.Background())
		cancel()
		stopCtx = c
	case "nil":
		stopCtx = nil
	default:
		return "", fmt.Errorf("unknown stop_context %q", spec.StopContext)
	}
	result := stopContextResult{
		StopError:        errorString(lc.Stop(stopCtx)),
		DerivedCancelled: isDone(derived),
	}
	return marshal(result)
}
