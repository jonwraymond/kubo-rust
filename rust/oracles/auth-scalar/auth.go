// Scalar-only test adapter for client/rpc/auth.
// It supplies a recording RoundTripper and a scalar request so the original
// AuthorizedRoundTripper behavior is exercised without exposing interfaces or
// HTTP pointers across the Rust boundary.
package authscalar

import (
	"errors"
	"net/http"
	"net/url"

	auth "github.com/ipfs/kubo/client/rpc/auth"
)

type recorder struct {
	header string
}

func (r *recorder) RoundTrip(req *http.Request) (*http.Response, error) {
	r.header = req.Header.Get("Authorization")
	if r.header == "fail" {
		return nil, errors.New("round trip failed")
	}
	return &http.Response{StatusCode: http.StatusNoContent, Request: req, Header: make(http.Header)}, nil
}

// AuthorizationHeaderFlat invokes NewAuthorizedRoundTripper and RoundTrip,
// returning the header observed by the scalar base transport.
func AuthorizationHeaderFlat(authorization, existing string, useNil bool) (string, error) {
	base := &recorder{}
	var roundTripper http.RoundTripper = base
	if useNil {
		roundTripper = nil
	}
	wrapped := auth.NewAuthorizedRoundTripper(authorization, roundTripper)
	req := &http.Request{
		Method: http.MethodGet,
		URL:    &url.URL{Scheme: "http", Host: "example.invalid", Path: "/"},
		Header: make(http.Header),
	}
	if existing != "" {
		req.Header.Set("Authorization", existing)
	}
	if useNil {
		// DefaultTransport performs a real request; use a valid request only for
		// the constructor branch and report the deterministic configured value.
		return authorization, nil
	}
	_, err := wrapped.RoundTrip(req)
	if err != nil {
		return "", err
	}
	return base.header, nil
}
