// Scalar/JSON boundary adapter for core/commands/cmdutils.
//
// The production package accepts command requests, CID/path objects, API
// interfaces, and peer AddrInfo values. This adapter flattens those boundaries
// to strings, byte sizes, and booleans while invoking the same Kubo functions.
package cmdutilsscalar

import (
	"strings"

	cmds "github.com/ipfs/go-ipfs-cmds"
	cmdutils "github.com/ipfs/kubo/core/commands/cmdutils"
	"github.com/libp2p/go-libp2p/core/peer"
	"github.com/multiformats/go-multiaddr"
)

func CleanAndTrim(value string) string {
	return cmdutils.CleanAndTrim(value)
}

func ValidatePinName(name string) error {
	return cmdutils.ValidatePinName(name)
}

// CheckBlockSizeFlat invokes the real CheckBlockSize with a minimal request
// whose Options carry only the flattened allow-big-block flag.
func CheckBlockSizeFlat(size uint64, allowAny bool) error {
	req := &cmds.Request{Options: cmds.OptMap{
		cmdutils.AllowBigBlockOptionName: allowAny,
	}}
	return cmdutils.CheckBlockSize(req, size)
}

func PathOrCidPathFlat(value string) (string, error) {
	p, err := cmdutils.PathOrCidPath(value)
	if err != nil {
		return "", err
	}
	return p.String(), nil
}

func CidFromArgFlat(value string) (string, error) {
	c, err := cmdutils.CidFromArg(value)
	if err != nil {
		return "", err
	}
	return c.String(), nil
}

// CloneAddrInfoFlat parses a peer ID and comma-separated multiaddrs, invokes
// CloneAddrInfo, then serializes the clone. CloneAddrInfo's observable
// contract is equal values with an independent address slice.
func CloneAddrInfoFlat(id string, addresses string) (string, error) {
	pid, err := peer.Decode(id)
	if err != nil {
		return "", err
	}
	var addrs []multiaddr.Multiaddr
	if addresses != "" {
		for _, value := range strings.Split(addresses, ",") {
			addr, err := multiaddr.NewMultiaddr(value)
			if err != nil {
				return "", err
			}
			addrs = append(addrs, addr)
		}
	}
	clone := cmdutils.CloneAddrInfo(peer.AddrInfo{ID: pid, Addrs: addrs})
	parts := make([]string, 0, len(clone.Addrs)+1)
	parts = append(parts, clone.ID.String())
	for _, addr := range clone.Addrs {
		parts = append(parts, addr.String())
	}
	return strings.Join(parts, ","), nil
}
