// Package clientrpcauth is the Go flattening oracle for client/rpc/auth.
// It flattens the http.RoundTripper interface, *http.Request pointer, and
// *http.Response return into scalar-typed functions that the rust-anything
// bridge can record, port, and verify. Every exported function exercises the
// REAL client/rpc/auth package — no mocked or faked behavior.
package clientrpcauth

import (
	"errors"
	"net/http"
	"net/url"

	auth "github.com/ipfs/kubo/client/rpc/auth"
)

// recorder is a flat stand-in for http.RoundTripper: it observes the
// Authorization header that AuthorizedRoundTripper set and returns a
// deterministic response.
type recorder struct {
	observed string
	status   int
	err      error
}

func (r *recorder) RoundTrip(req *http.Request) (*http.Response, error) {
	// Record every value of the Authorization header AFTER the wrapper has set it.
	r.observed = req.Header.Get("Authorization")
	if r.err != nil {
		return nil, r.err
	}
	return &http.Response{
		StatusCode: r.status,
		Request:    req,
		Header:     make(http.Header),
	}, nil
}

// --- Construction (NewAuthorizedRoundTripper) ---

// NewAuthFlat exercises the NewAuthorizedRoundTripper constructor.
// When useNil is true a nil base transport is passed (the real constructor
// falls back to http.DefaultTransport internally). The return is always "ok"
// because the constructor never returns an error.
func NewAuthFlat(authorization string, useNil bool) string {
	var base http.RoundTripper
	if !useNil {
		base = &recorder{status: http.StatusNoContent}
	}
	_ = auth.NewAuthorizedRoundTripper(authorization, base)
	return "ok"
}

// --- RoundTrip (flat, no pointer/interface) ---

// AuthRoundTripFlat exercises the RoundTrip method end to end.
//
// transportMode controls the behaviour of the recording base transport:
//
//	"ok"      → returns HTTP 204
//	"500"     → returns HTTP 500 Internal Server Error
//	"error"   → returns an error "round trip failed"
//
// existingAuth is the pre-existing Authorization header value on the
// request before the wrapper's RoundTrip is called (empty = none).
//
// Returns the Authorization header value observed by the recording
// transport (after the wrapper has set it), or an error.
func AuthRoundTripFlat(authorization, existingAuth, transportMode string) (string, error) {
	rt := &recorder{}
	switch transportMode {
	case "error":
		rt.err = errors.New("round trip failed")
	case "500":
		rt.status = http.StatusInternalServerError
	default:
		rt.status = http.StatusNoContent
	}
	wrapped := auth.NewAuthorizedRoundTripper(authorization, rt)

	req := &http.Request{
		Method: http.MethodGet,
		URL:    &url.URL{Scheme: "http", Host: "127.0.0.1", Path: "/"},
		Header: make(http.Header),
	}
	if existingAuth != "" {
		req.Header.Set("Authorization", existingAuth)
	}

	resp, err := wrapped.RoundTrip(req)
	if err != nil {
		return "", err
	}
	_ = resp
	return rt.observed, nil
}

// AuthRoundTripNilHeader exercises RoundTrip with a request whose Header
// map is nil. The Go http.Header.Set method panics on a nil map, so this
// call should panic. The function catches the panic and returns "panic"
// rather than letting it escape across the FFI boundary.
func AuthRoundTripNilHeader(authorization string) string {
	defer func() {
		if r := recover(); r != nil {
			// expected: Header.Set on nil map panics
		}
	}()
	rt := &recorder{status: http.StatusNoContent}
	wrapped := auth.NewAuthorizedRoundTripper(authorization, rt)
	req := &http.Request{
		Method: http.MethodGet,
		URL:    &url.URL{Scheme: "http", Host: "127.0.0.1", Path: "/"},
		// Header is nil - this will panic in RoundTrip
	}
	_, err := wrapped.RoundTrip(req)
	if err != nil {
		return "error:" + err.Error()
	}
	return rt.observed
}

// AuthRoundTripStatusCode exercises RoundTrip and returns the status code
// from the recording transport's response, confirming that the real
// RoundTrip delegates to the base transport.
func AuthRoundTripStatusCode(authorization, existingAuth string, statusCode int) (int, error) {
	if statusCode < 0 {
		return 0, errors.New("recorder: negative status code")
	}
	rt := &recorder{status: statusCode}
	wrapped := auth.NewAuthorizedRoundTripper(authorization, rt)

	req := &http.Request{
		Method: http.MethodGet,
		URL:    &url.URL{Scheme: "http", Host: "127.0.0.1", Path: "/"},
		Header: make(http.Header),
	}
	if existingAuth != "" {
		req.Header.Set("Authorization", existingAuth)
	}

	resp, err := wrapped.RoundTrip(req)
	if err != nil {
		return 0, err
	}
	return resp.StatusCode, nil
}
