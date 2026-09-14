# Glossary

Domain terms from upstream Kubo, mapped to Rust names in the port.

| Go term | Meaning | Rust name |
|---|---|---|
| CID | Content Identifier — a self-describing hash | `Cid` (kubo_rs::cid) |
| CIDv0 | Base58btc-encoded multihash, implicit dag-pb | `Cid { version: 0 }` |
| CIDv1 | Versioned CID with codec prefix | `Cid { version: 1 }` |
| dag-pb | Protobuf DAG format, codec 0x70 | `CODEC_DAG_PB` |
| raw | Raw bytes codec, 0x55 | `CODEC_RAW` |
| UnixFS | File/directory metadata in dag-pb Data field | `UnixFs` (kubo_rs::dag) |
| PBNode | Protobuf node: Links then Data | `Node` (kubo_rs::dag) |
| PBLink | A single link in a PBNode: Hash, Name, Tsize | `Link` (kubo_rs::dag) |
| Tsize | Cumulative subtree size of linked node | `Link::tsize` |
| multihash | Self-describing hash (code + length + digest) | Built into CID encoding |
| Blockstore | On-disk key-value store for blocks | `BlockStore` (kubo_rs::blockstore) |
| chunker | Fixed-size file splitter, default 262144 | `CHUNK_SIZE` |
| IPFS_PATH | Repository directory environment variable | `KUBO_RS_PATH` |
| repo | IPFS repository directory | `.kubo-rs/` or `KUBO_RS_PATH` |
| offline | Operate without network | Default mode (no daemon) |
| raw-leaves | Use raw codec for leaf blocks | `AddOptions::raw_leaves` |
| pin | Keep blocks from garbage collection | Not yet implemented |
| GC | Garbage collection | Not yet implemented |
| MFS | Mutable File System | Not yet implemented |
| IPNS | InterPlanetary Name System | Not yet implemented |
| Bitswap | Block exchange protocol | Not yet implemented |
| DHT | Distributed Hash Table for peer routing | Not yet implemented |
| libp2p | Peer-to-peer networking stack | Not yet implemented |