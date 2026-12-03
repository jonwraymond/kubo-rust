// Scalar/JSON boundary adapter for blocks/blockstoreutil.
//
// The production package accepts context.Context, GCBlockstore and Pinner
// interfaces, and result channels. This adapter flattens those boundaries to
// JSON records of CID strings, pin-mode integers, presence/error tables and
// booleans while invoking the real Kubo functions against injectable fakes.
// The fakes only deliver data; every filtering and error-message decision
// being ported belongs to blocks/blockstoreutil itself.
package blockstoreutilflat

import (
	"context"
	"encoding/json"
	"errors"

	bs "github.com/ipfs/boxo/blockstore"
	blocks "github.com/ipfs/go-block-format"
	pin "github.com/ipfs/boxo/pinning/pinner"
	cid "github.com/ipfs/go-cid"
	ipld "github.com/ipfs/go-ipld-format"

	blockstoreutil "github.com/ipfs/kubo/blocks/blockstoreutil"
)

type removedBlockJSON struct {
	Hash  string `json:"hash"`
	Error string `json:"error"`
}

type filterPinnedSpec struct {
	Cids     []string `json:"cids"`
	Modes    []int    `json:"modes"`
	Vias     []string `json:"vias"`
	PinError string   `json:"pin_error"`
}

type rmBlocksSpec struct {
	Cids      []string `json:"cids"`
	Modes     []int    `json:"modes"`
	Vias      []string `json:"vias"`
	PinError  string   `json:"pin_error"`
	Present   []bool   `json:"present"`
	HasErrors []string `json:"has_errors"`
	DelErrors []string `json:"del_errors"`
	Quiet     bool     `json:"quiet"`
	Force     bool     `json:"force"`
}

type fakeUnlocker struct{}

func (fakeUnlocker) Unlock(context.Context) {}

type fakeBlockstore struct {
	present map[string]bool
	hasErr  map[string]error
	delErr  map[string]error
}

func (f *fakeBlockstore) DeleteBlock(_ context.Context, c cid.Cid) error {
	return f.delErr[c.String()]
}

func (f *fakeBlockstore) Has(_ context.Context, c cid.Cid) (bool, error) {
	if err, ok := f.hasErr[c.String()]; ok {
		return false, err
	}
	return f.present[c.String()], nil
}

func (f *fakeBlockstore) Get(context.Context, cid.Cid) (blocks.Block, error) {
	return nil, errors.New("fakeBlockstore: Get not implemented")
}

func (f *fakeBlockstore) GetSize(context.Context, cid.Cid) (int, error) {
	return 0, errors.New("fakeBlockstore: GetSize not implemented")
}

func (f *fakeBlockstore) Put(context.Context, blocks.Block) error {
	return errors.New("fakeBlockstore: Put not implemented")
}

func (f *fakeBlockstore) PutMany(context.Context, []blocks.Block) error {
	return errors.New("fakeBlockstore: PutMany not implemented")
}

func (f *fakeBlockstore) AllKeysChan(context.Context) (<-chan cid.Cid, error) {
	ch := make(chan cid.Cid)
	close(ch)
	return ch, nil
}

func (f *fakeBlockstore) GCLock(context.Context) bs.Unlocker {
	return fakeUnlocker{}
}

func (f *fakeBlockstore) PinLock(context.Context) bs.Unlocker {
	return fakeUnlocker{}
}

func (f *fakeBlockstore) GCRequested(context.Context) bool { return false }

type fakePinner struct {
	results []pin.Pinned
	err     error
}

func (p *fakePinner) IsPinned(context.Context, cid.Cid) (string, bool, error) {
	return "", false, errors.New("fakePinner: IsPinned not implemented")
}

func (p *fakePinner) IsPinnedWithType(context.Context, cid.Cid, pin.Mode) (string, bool, error) {
	return "", false, errors.New("fakePinner: IsPinnedWithType not implemented")
}

func (p *fakePinner) Pin(context.Context, ipld.Node, bool, string) error {
	return errors.New("fakePinner: Pin not implemented")
}

func (p *fakePinner) Unpin(context.Context, cid.Cid, bool) error {
	return errors.New("fakePinner: Unpin not implemented")
}

func (p *fakePinner) Update(context.Context, cid.Cid, cid.Cid, bool) error {
	return errors.New("fakePinner: Update not implemented")
}

func (p *fakePinner) CheckIfPinned(context.Context, ...cid.Cid) ([]pin.Pinned, error) {
	return p.results, p.err
}

func (p *fakePinner) CheckIfPinnedWithType(context.Context, pin.Mode, bool, ...cid.Cid) ([]pin.Pinned, error) {
	return nil, errors.New("fakePinner: CheckIfPinnedWithType not implemented")
}

func (p *fakePinner) PinWithMode(context.Context, cid.Cid, pin.Mode, string) error {
	return errors.New("fakePinner: PinWithMode not implemented")
}

func (p *fakePinner) Flush(context.Context) error { return nil }

func (p *fakePinner) DirectKeys(context.Context, bool) <-chan pin.StreamedPin {
	ch := make(chan pin.StreamedPin)
	close(ch)
	return ch
}

func (p *fakePinner) RecursiveKeys(context.Context, bool) <-chan pin.StreamedPin {
	ch := make(chan pin.StreamedPin)
	close(ch)
	return ch
}

func (p *fakePinner) InternalPins(context.Context, bool) <-chan pin.StreamedPin {
	ch := make(chan pin.StreamedPin)
	close(ch)
	return ch
}

func (p *fakePinner) Close() error { return nil }

// decodeInputs decodes the shared CID/mode/via inputs and builds the pinner
// result set exactly as a real pinner would answer CheckIfPinned.
func decodeInputs(cidsJSON []string, modes []int, vias []string, pinError string) ([]cid.Cid, *fakePinner, error) {
	if len(cidsJSON) != len(modes) || len(cidsJSON) != len(vias) {
		return nil, nil, errors.New("cids, modes and vias must have equal length")
	}
	cids := make([]cid.Cid, len(cidsJSON))
	results := make([]pin.Pinned, len(cidsJSON))
	for i, raw := range cidsJSON {
		c, err := cid.Decode(raw)
		if err != nil {
			return nil, nil, err
		}
		cids[i] = c
		entry := pin.Pinned{Key: c, Mode: pin.Mode(modes[i])}
		if vias[i] != "" {
			via, err := cid.Decode(vias[i])
			if err != nil {
				return nil, nil, err
			}
			entry.Via = via
		}
		results[i] = entry
	}
	var pinErr error
	if pinError != "" {
		pinErr = errors.New(pinError)
	}
	return cids, &fakePinner{results: results, err: pinErr}, nil
}

func drainOut(out <-chan any) []removedBlockJSON {
	msgs := make([]removedBlockJSON, 0)
	for v := range out {
		rb := v.(*blockstoreutil.RemovedBlock)
		entry := removedBlockJSON{Hash: rb.Hash}
		if rb.Error != nil {
			entry.Error = rb.Error.Error()
		}
		msgs = append(msgs, entry)
	}
	return msgs
}

// FilterPinnedFlat invokes the real FilterPinned with a fake pinner built
// from the flattened pin-check results and drains the output channel into a
// JSON record of the kept CIDs and the emitted RemovedBlock messages.
func FilterPinnedFlat(specJSON string) (string, error) {
	var spec filterPinnedSpec
	if err := json.Unmarshal([]byte(specJSON), &spec); err != nil {
		return "", err
	}
	cids, pinner, err := decodeInputs(spec.Cids, spec.Modes, spec.Vias, spec.PinError)
	if err != nil {
		return "", err
	}
	out := make(chan any, len(cids)+1)
	stillOkay := blockstoreutil.FilterPinned(context.Background(), pinner, out, cids)
	close(out)
	still := make([]string, 0, len(stillOkay))
	for _, c := range stillOkay {
		still = append(still, c.String())
	}
	payload, err := json.Marshal(map[string]any{
		"still_okay": still,
		"out":        drainOut(out),
	})
	if err != nil {
		return "", err
	}
	return string(payload), nil
}

// RmBlocksFlat invokes the real RmBlocks with a fake GCBlockstore and pinner
// built from the flattened tables, then drains the result channel in order.
func RmBlocksFlat(specJSON string) (string, error) {
	var spec rmBlocksSpec
	if err := json.Unmarshal([]byte(specJSON), &spec); err != nil {
		return "", err
	}
	cids, pinner, err := decodeInputs(spec.Cids, spec.Modes, spec.Vias, spec.PinError)
	if err != nil {
		return "", err
	}
	present := map[string]bool{}
	hasErr := map[string]error{}
	delErr := map[string]error{}
	for i, c := range cids {
		key := c.String()
		if i < len(spec.Present) && spec.Present[i] {
			present[key] = true
		}
		if i < len(spec.HasErrors) && spec.HasErrors[i] != "" {
			hasErr[key] = errors.New(spec.HasErrors[i])
		}
		if i < len(spec.DelErrors) && spec.DelErrors[i] != "" {
			delErr[key] = errors.New(spec.DelErrors[i])
		}
	}
	store := &fakeBlockstore{present: present, hasErr: hasErr, delErr: delErr}
	opts := blockstoreutil.RmBlocksOpts{Quiet: spec.Quiet, Force: spec.Force}
	out, err := blockstoreutil.RmBlocks(context.Background(), store, pinner, cids, opts)
	if err != nil {
		return "", err
	}
	payload, err := json.Marshal(map[string]any{"out": drainOut(out)})
	if err != nil {
		return "", err
	}
	return string(payload), nil
}
