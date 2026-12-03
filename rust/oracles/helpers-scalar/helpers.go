// Scalar-only test adapter for core/node/helpers.
// It replaces context.Context and fx.Lifecycle with a scalar lifecycle driver,
// then observes cancellation after Stop.
package helpersscalar

import (
	"context"

	helpers "github.com/ipfs/kubo/core/node/helpers"
	"go.uber.org/fx"
)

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
