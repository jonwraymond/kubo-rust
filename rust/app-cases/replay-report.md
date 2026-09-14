# App replay

Build: `/root/work/kubo-upstream/rust/app/target/debug/kubo`

Passed: 209/571

Fallback rate: 99.5% (568/571 cases answered by the original)

## Failing cases

### example-001-shutdown

Arguments: `shutdown`

stderr:

```diff
- Error: lock $TMPDIR/kubo-record-repo/repo.lock: someone else has the lock
+ Error: lock /root/.ipfs/repo.lock: someone else has the lock
```

### example-002-config

Arguments: `config --json Addresses.Swarm '["/ip4/0.0.0.0/tcp/4101","/ip4/0.0.0.0/udp/4101/quic-v1"]'`

status:

```diff
expected exit code 1, got exit code 0
```

### example-003-config

Arguments: `config Addresses.API /ip4/127.0.0.1/tcp/5101`

status:

```diff
expected exit code 0, got exit code 1
```

### example-004-config

Arguments: `config Addresses.Gateway /ip4/127.0.0.1/tcp/8181`

stderr:

```diff
- Error: lock $TMPDIR/kubo-record-repo/repo.lock: someone else has the lock
+ Error: lock /root/.ipfs/repo.lock: someone else has the lock
```

### example-005-daemon

Arguments: `daemon`

stderr:

```diff
- Error: lock $TMPDIR/kubo-record-repo/repo.lock: someone else has the lock
+ Error: lock /root/.ipfs/repo.lock: someone else has the lock
```

### example-006-config

Arguments: `config --json Swarm.DisableNatPortMap false`

status:

```diff
expected exit code 0, got exit code 1
```

### example-007-config

Arguments: `config AutoTLS.RegistrationDelay 5s`

stderr:

```diff
- Error: lock $TMPDIR/kubo-record-repo/repo.lock: someone else has the lock
+ Error: lock /root/.ipfs/repo.lock: someone else has the lock
```

### example-010-add

Arguments: `add -q --cid-version 1`

stderr:

```diff
- Error: lock $TMPDIR/kubo-record-repo/repo.lock: someone else has the lock
+ Error: lock /root/.ipfs/repo.lock: someone else has the lock
```

### example-011-cat

Arguments: `cat bafkreicouv3sksjuzxb3rbb6rziy6duakk2aikegsmtqtz5rsuppjorxsa`

stderr:

```diff
- Error: lock $TMPDIR/kubo-record-repo/repo.lock: someone else has the lock
+ Error: lock /root/.ipfs/repo.lock: someone else has the lock
```

### example-014-cat

Arguments: `cat QmWATWQ7fVPP2EFGu71UkfnqhYXDYH566qy47CnJDgvs8u`

stderr:

```diff
- Error: lock $TMPDIR/kubo-record-repo/repo.lock: someone else has the lock
+ Error: lock /root/.ipfs/repo.lock: someone else has the lock
```

### example-015-dag

Arguments: `dag get QmWATWQ7fVPP2EFGu71UkfnqhYXDYH566qy47CnJDgvs8u`

stderr:

```diff
- Error: lock $TMPDIR/kubo-record-repo/repo.lock: someone else has the lock
+ Error: lock /root/.ipfs/repo.lock: someone else has the lock
```

### example-017-files

Arguments: `files cp /ipfs/QmWATWQ7fVPP2EFGu71UkfnqhYXDYH566qy47CnJDgvs8u /docs/hello.txt`

stderr:

```diff
- Error: lock $TMPDIR/kubo-record-repo/repo.lock: someone else has the lock
+ Error: lock /root/.ipfs/repo.lock: someone else has the lock
```

### example-020-cat

Arguments: `cat QmZULkCELmmk5XNfCgTnCyFgAVxBRBXyDHGGMVoLFLiXEN`

stderr:

```diff
- Error: lock $TMPDIR/kubo-record-repo/repo.lock: someone else has the lock
+ Error: lock /root/.ipfs/repo.lock: someone else has the lock
```

### example-021-resolve

Arguments: `resolve -r /ipns/webui.ipfs.io`

stderr:

```diff
- Error: lock $TMPDIR/kubo-record-repo/repo.lock: someone else has the lock
+ Error: lock /root/.ipfs/repo.lock: someone else has the lock
```

### example-023-dag

Arguments: `dag stat bafybeiednzu62vskme5wpoj4bjjikeg3xovfpp4t7vxk5ty2jxdi4mv4bu --offline`

stderr:

```diff
- Error: lock $TMPDIR/kubo-record-repo/repo.lock: someone else has the lock
+ Error: lock /root/.ipfs/repo.lock: someone else has the lock
```

### example-031-config

Arguments: `config Routing.Type --json '"custom"'`

stderr:

```diff
- Error: lock $TMPDIR/kubo-record-repo/repo.lock: someone else has the lock
+ Error: lock /root/.ipfs/repo.lock: someone else has the lock
```

### example-033-files

Arguments: `files cp /ipfs/QmCID /mfs-cats/cat.jpg`

stderr:

```diff
- Error: lock $TMPDIR/kubo-record-repo/repo.lock: someone else has the lock
+ Error: lock /root/.ipfs/repo.lock: someone else has the lock
```

### example-034-pin

Arguments: `pin rm QmCID`

stderr:

```diff
- Error: lock $TMPDIR/kubo-record-repo/repo.lock: someone else has the lock
+ Error: lock /root/.ipfs/repo.lock: someone else has the lock
```

### example-037-config

Arguments: `config --json Swarm.ConnMgr '{}'`

stderr:

```diff
- Error: lock $TMPDIR/kubo-record-repo/repo.lock: someone else has the lock
+ Error: lock /root/.ipfs/repo.lock: someone else has the lock
```

### example-038-dag

Arguments: `dag put`

stderr:

```diff
- Error: lock $TMPDIR/kubo-record-repo/repo.lock: someone else has the lock
+ Error: lock /root/.ipfs/repo.lock: someone else has the lock
```

### example-039-dag

Arguments: `dag get bafyreico7mjtqtqhvawro3yud5uqn6sc33nzqb7b5j2d7pdmzer5nab4t4`

stderr:

```diff
- Error: lock $TMPDIR/kubo-record-repo/repo.lock: someone else has the lock
+ Error: lock /root/.ipfs/repo.lock: someone else has the lock
```

### example-040-dag

Arguments: `dag put`

stderr:

```diff
- Error: lock $TMPDIR/kubo-record-repo/repo.lock: someone else has the lock
+ Error: lock /root/.ipfs/repo.lock: someone else has the lock
```

### example-041-resolve

Arguments: `resolve /ipfs/bafyreihspwy3zlkzgphmec5d3xb5g5njrqwotd46lyubnelbzktnmsxkq4/test.jpg`

stderr:

```diff
- Error: lock $TMPDIR/kubo-record-repo/repo.lock: someone else has the lock
+ Error: lock /root/.ipfs/repo.lock: someone else has the lock
```

### example-042-dag

Arguments: `dag stat bafyreihspwy3zlkzgphmec5d3xb5g5njrqwotd46lyubnelbzktnmsxkq4`

stderr:

```diff
- Error: lock $TMPDIR/kubo-record-repo/repo.lock: someone else has the lock
+ Error: lock /root/.ipfs/repo.lock: someone else has the lock
```

### example-043-dag

Arguments: `dag get '$DIR_CID'`

stderr:

```diff
- Error: lock $TMPDIR/kubo-record-repo/repo.lock: someone else has the lock
+ Error: lock /root/.ipfs/repo.lock: someone else has the lock
```

### example-044-name

Arguments: `name publish '/ipfs/$FILE_CID' --key=test --ttl=30m`

stderr:

```diff
- Error: lock $TMPDIR/kubo-record-repo/repo.lock: someone else has the lock
+ Error: lock /root/.ipfs/repo.lock: someone else has the lock
```

### example-045-dag

Arguments: `dag stat --progress=false QmfXuRxzyVy5H2LssLgtXrKCrNvDY8UBvMp2aoW8LS8AYA QmfZDyu2UFfUhL4VdHaw7Hofivmn5D4DdQj38Lwo86RsnB`

stderr:

```diff
- Error: lock $TMPDIR/kubo-record-repo/repo.lock: someone else has the lock
+ Error: lock /root/.ipfs/repo.lock: someone else has the lock
```

### example-046-config

Arguments: `config --json Swarm.Transports.Multiplexers.Mplex 200`

stderr:

```diff
- Error: lock $TMPDIR/kubo-record-repo/repo.lock: someone else has the lock
+ Error: lock /root/.ipfs/repo.lock: someone else has the lock
```

### example-048-files

Arguments: `files stat /ipfs/QmczQr4XS1rRnWVopyg5Chr9EQ7JKpbhgnrjpb5kTQ1DKQ`

stderr:

```diff
- Error: lock $TMPDIR/kubo-record-repo/repo.lock: someone else has the lock
+ Error: lock /root/.ipfs/repo.lock: someone else has the lock
```

### example-049-config

Arguments: `config Addresses.API /unix$TMPDIR/kubo.socket`

stderr:

```diff
- Error: lock $TMPDIR/kubo-record-repo/repo.lock: someone else has the lock
+ Error: lock /root/.ipfs/repo.lock: someone else has the lock
```

### example-052-config

Arguments: `config --json AutoTLS.Enabled true`

stderr:

```diff
- Error: lock $TMPDIR/kubo-record-repo/repo.lock: someone else has the lock
+ Error: lock /root/.ipfs/repo.lock: someone else has the lock
```

### example-053-config

Arguments: `config --json AutoTLS.RegistrationDelay 0`

stderr:

```diff
- Error: lock $TMPDIR/kubo-record-repo/repo.lock: someone else has the lock
+ Error: lock /root/.ipfs/repo.lock: someone else has the lock
```

### example-054-config

Arguments: `config --json HTTPRetrieval.Enabled true`

stderr:

```diff
- Error: lock $TMPDIR/kubo-record-repo/repo.lock: someone else has the lock
+ Error: lock /root/.ipfs/repo.lock: someone else has the lock
```

### example-055-config

Arguments: `config show --expand-auto`

stdout:

```diff
  ⋮
      "API": "/ip4/127.0.0.1/tcp/5101",
      "Announce": [],
      "AppendAnnounce": [],
-     "Gateway": "/ip4/127.0.0.1/tcp/8080",
+     "Gateway": "İstanbul",
      "NoAnnounce": [],
      "Swarm": [
        "/ip4/0.0.0.0/tcp/4101",
  ⋮
    },
    "AutoConf": {},
    "AutoNAT": {},
-   "AutoTLS": {},
+   "AutoTLS": {
+     "RegistrationDelay": null
+   },
    "Bitswap": {},
-   "Bootstrap": [
-     "/dnsaddr/bootstrap.libp2p.io/p2p/QmNnooDu7bfjPFoTZYxMNLWUQJyrVwtbZg5gBMjTezGAJN",
-     "/dnsaddr/bootstrap.libp2p.io/p2p/QmQCU2EcMqAqQPR2i9bChDtGNJchTbq5TbXJJ16u19uLTa",
-     "/dnsaddr/bootstrap.libp2p.io/p2p/QmbLHAnMoJPWSCR5Zhtx6BHJX9KiKNN6tpvbUcqanj75Nb",
-     "/dnsaddr/bootstrap.libp2p.io/p2p/QmcZf59bWwK5XFi76CZX8cbJ4BhTzzA3gU1ZjYZcYW3dwt",
-     "/dnsaddr/va1.bootstrap.libp2p.io/p2p/12D3KooWKnDdG3iXw9eTFijk3EWSunZcFi54Zka4wmtqtt6rPxc8",
-     "/ip4/104.131.131.82/tcp/4001/p2p/QmaCpDMGvV2BGHeYERUEnRQAwe3N8SzbUtfsmvsqQLuvuJ",
-     "/ip4/104.131.131.82/udp/4001/quic-v1/p2p/QmaCpDMGvV2BGHeYERUEnRQAwe3N8SzbUtfsmvsqQLuvuJ"
-   ],
+   "Bootstrap": [],
    "DNS": {
      "Resolvers": {
-       "eth.": "https://dns.eth.limo/dns-query"
+       "eth.": "https://dns.eth.link/dns-query"
      }
    },
    "Datastore": {
  ⋮
      "DeserializedResponses": null,
      "DisableHTMLErrors": null,
      "ExposeRoutingAPI": null,
-     "HTTPHeaders": {},
+     "HTTPHeaders": {
+       "Access-Control-Allow-Origin": [
+         "localhost"
+       ]
+     },
      "NoDNSLink": false,
      "NoFetch": false,
      "PublicGateways": null,
  ⋮
    },
    "HTTPRetrieval": {},
    "Identity": {
-     "PeerID": "12D3KooWJUWx3yLgxqCyiQv7vwC3S3bPvgjmHBN1qvBsYFtPp8Z2"
+     "PeerID": "12D3KooWRJkPJiHrZwsJf1igkaQM6HrjMD8LaVNFfY3846u6uwde"
    },
    "Import": {
      "BatchMaxNodes": null,
      "BatchMaxSize": null,
-     "CidVersion": null,
+     "CidVersion": 0,
      "FastProvideDAG": null,
      "FastProvideRoot": null,
      "FastProvideWait": null,
  ⋮
      "DisableNatPortMap": false,
      "RelayClient": {},
      "RelayService": {},
-     "ResourceMgr": {},
+     "ResourceMgr": {
+       "Enabled": false
+     },
      "Transports": {
        "Multiplexers": {},
        "Network": {},
  ⋮
```

### example-056-config

Arguments: `config Bootstrap --expand-auto`

status:

```diff
expected exit code 1, got exit code 0
```

stdout:

```diff
+ []
```

stderr:

```diff
- Error: lock $TMPDIR/kubo-record-repo/repo.lock: someone else has the lock
```

### example-057-config

Arguments: `config Routing.DelegatedRouters --expand-auto`

stderr:

```diff
- Error: lock $TMPDIR/kubo-record-repo/repo.lock: someone else has the lock
+ Error: lock /root/.ipfs/repo.lock: someone else has the lock
```

### example-058-config

Arguments: `config DNS.Resolvers --expand-auto`

stderr:

```diff
- Error: lock $TMPDIR/kubo-record-repo/repo.lock: someone else has the lock
+ Error: lock /root/.ipfs/repo.lock: someone else has the lock
```

### example-060-config

Arguments: `config Bootstrap '["auto"]'`

stderr:

```diff
- Error: lock $TMPDIR/kubo-record-repo/repo.lock: someone else has the lock
+ Error: lock /root/.ipfs/repo.lock: someone else has the lock
```

### example-061-config

Arguments: `config --json DNS.Resolvers '{".": ["https://dns.example.com/dns-query"], "eth.": ["auto"]}'`

stderr:

```diff
- Error: lock $TMPDIR/kubo-record-repo/repo.lock: someone else has the lock
+ Error: lock /root/.ipfs/repo.lock: someone else has the lock
```

### example-063-pin

Arguments: `pin ls --names`

stderr:

```diff
- Error: lock $TMPDIR/kubo-record-repo/repo.lock: someone else has the lock
+ Error: lock /root/.ipfs/repo.lock: someone else has the lock
```

### example-064-name

Arguments: `name publish --allow-offline /ipfs/QmHash`

stderr:

```diff
- Error: lock $TMPDIR/kubo-record-repo/repo.lock: someone else has the lock
+ Error: lock /root/.ipfs/repo.lock: someone else has the lock
```

### example-065-name

Arguments: `name publish --allow-delegated /ipfs/QmHash`

stderr:

```diff
- Error: lock $TMPDIR/kubo-record-repo/repo.lock: someone else has the lock
+ Error: lock /root/.ipfs/repo.lock: someone else has the lock
```

### example-069-p2p

Arguments: `p2p listen /x/ssh /ip4/127.0.0.1/tcp/22 --foreground`

stderr:

```diff
- Error: lock $TMPDIR/kubo-record-repo/repo.lock: someone else has the lock
+ Error: lock /root/.ipfs/repo.lock: someone else has the lock
```

### example-070-files

Arguments: `files chroot --confirm`

stderr:

```diff
- Error: opening repo (is the daemon running?): lock $TMPDIR/kubo-record-repo/repo.lock: someone else has the lock
+ Error: opening repo (is the daemon running?): lock /root/.ipfs/repo.lock: someone else has the lock
```

### example-073-swarm

Arguments: `swarm addrs local`

stderr:

```diff
- Error: lock $TMPDIR/kubo-record-repo/repo.lock: someone else has the lock
+ Error: lock /root/.ipfs/repo.lock: someone else has the lock
```

### example-074-config

Arguments: `config --json Addresses.NoAnnounce '["/ip4/172.17.0.0/ipcidr/16"]'`

stderr:

```diff
- Error: lock $TMPDIR/kubo-record-repo/repo.lock: someone else has the lock
+ Error: lock /root/.ipfs/repo.lock: someone else has the lock
```

### example-077-config

Arguments: `config profile apply server`

stderr:

```diff
- Error: lock $TMPDIR/kubo-record-repo/repo.lock: someone else has the lock
+ Error: lock /root/.ipfs/repo.lock: someone else has the lock
```

### example-080-key

Arguments: `key gen mykey`

stderr:

```diff
- Error: lock $TMPDIR/kubo-record-repo/repo.lock: someone else has the lock
+ Error: lock /root/.ipfs/repo.lock: someone else has the lock
```

### example-083-dag

Arguments: `dag stat bafybeihpetclqvwb4qnmumvcn7nh4pxrtugrlpw4jgjpqicdxsv7opdm6e`

stderr:

```diff
- Error: lock $TMPDIR/kubo-record-repo/repo.lock: someone else has the lock
+ Error: lock /root/.ipfs/repo.lock: someone else has the lock
```

### example-084-config

Arguments: `config Routing.Type autoclient`

stderr:

```diff
- Error: lock $TMPDIR/kubo-record-repo/repo.lock: someone else has the lock
+ Error: lock /root/.ipfs/repo.lock: someone else has the lock
```

### example-085-init

Arguments: `init --profile=flatfs-pebbleds`

file $TMP_REPO/blocks/diskUsage.cache:

```diff
- {"diskUsage":13452,"accuracy":"initial-exact"}
+ {"diskUsage":1344,"accuracy":"initial-exact"}
```

file $TMP_REPO/pebbleds/000002.log:

```diff
binary content differs (454 bytes expected, 454 bytes got)
```

file $TMP_REPO/pebbleds/000005.sst:

```diff
binary content differs (982 bytes expected, 982 bytes got)
```

file $TMP_REPO/pebbleds/MANIFEST-000001:

```diff
binary content differs (216 bytes expected, 216 bytes got)
```

### example-087-daemon

Arguments: `daemon`

stderr:

```diff
- Error: lock $TMPDIR/kubo-record-repo/repo.lock: someone else has the lock
+ Error: lock /root/.ipfs/repo.lock: someone else has the lock
```

### example-089-daemon

Arguments: `daemon`

stderr:

```diff
- Error: lock $TMPDIR/kubo-record-repo/repo.lock: someone else has the lock
+ Error: lock /root/.ipfs/repo.lock: someone else has the lock
```

### example-090-resolve

Arguments: `resolve -r /ipns/dnslink-test2.example.com`

stderr:

```diff
- Error: lock $TMPDIR/kubo-record-repo/repo.lock: someone else has the lock
+ Error: DNSLink lookup for "dnslink-test2.example.com." failed: could not resolve name: DNSLink lookup could not find a TXT record (https://docs.ipfs.tech/concepts/dnslink/)
```

### example-091-config

Arguments: `config Routing.Type auto`

stderr:

```diff
- Error: lock $TMPDIR/kubo-record-repo/repo.lock: someone else has the lock
+ Error: lock /root/.ipfs/repo.lock: someone else has the lock
```

### example-092-daemon

Arguments: `daemon`

stderr:

```diff
- Error: lock $TMPDIR/kubo-record-repo/repo.lock: someone else has the lock
+ Error: lock /root/.ipfs/repo.lock: someone else has the lock
```

### example-093-daemon

Arguments: `daemon`

stderr:

```diff
- Error: lock $TMPDIR/kubo-record-repo/repo.lock: someone else has the lock
+ Error: lock /root/.ipfs/repo.lock: someone else has the lock
```

### example-094-bootstrap

Arguments: `bootstrap rm --all`

stderr:

```diff
- Error: lock $TMPDIR/kubo-record-repo/repo.lock: someone else has the lock
+ Error: lock /root/.ipfs/repo.lock: someone else has the lock
```

### example-095-daemon

Arguments: `daemon --mount`

stderr:

```diff
- Error: lock $TMPDIR/kubo-record-repo/repo.lock: someone else has the lock
+ Error: lock /root/.ipfs/repo.lock: someone else has the lock
```

### example-096-mount

Arguments: `mount`

stderr:

```diff
- Error: lock $TMPDIR/kubo-record-repo/repo.lock: someone else has the lock
+ Error: lock /root/.ipfs/repo.lock: someone else has the lock
```

### example-097-config

Arguments: `config --json Mounts.FuseAllowOther true`

stderr:

```diff
- Error: lock $TMPDIR/kubo-record-repo/repo.lock: someone else has the lock
+ Error: lock /root/.ipfs/repo.lock: someone else has the lock
```

### example-099-config

Arguments: `config --json Mounts.StoreMtime true`

stderr:

```diff
- Error: lock $TMPDIR/kubo-record-repo/repo.lock: someone else has the lock
+ Error: lock /root/.ipfs/repo.lock: someone else has the lock
```

### example-100-config

Arguments: `config --json Mounts.StoreMode true`

stderr:

```diff
- Error: lock $TMPDIR/kubo-record-repo/repo.lock: someone else has the lock
+ Error: lock /root/.ipfs/repo.lock: someone else has the lock
```

### example-102-name

Arguments: `name publish bafybeidhkumeonuwkebh2i4fc7o7lguehauradvlk57gzake6ggjsy372a`

stderr:

```diff
- Error: lock $TMPDIR/kubo-record-repo/repo.lock: someone else has the lock
+ Error: lock /root/.ipfs/repo.lock: someone else has the lock
```

### example-103-daemon

Arguments: `daemon --mount`

stderr:

```diff
- Error: lock $TMPDIR/kubo-record-repo/repo.lock: someone else has the lock
+ Error: lock /root/.ipfs/repo.lock: someone else has the lock
```

### example-104-config

Arguments: `config --json Gateway.NoFetch true`

stderr:

```diff
- Error: lock $TMPDIR/kubo-record-repo/repo.lock: someone else has the lock
+ Error: lock /root/.ipfs/repo.lock: someone else has the lock
```

### example-105-config

Arguments: `config --json Gateway.NoDNSLink true`

stderr:

```diff
- Error: lock $TMPDIR/kubo-record-repo/repo.lock: someone else has the lock
+ Error: lock /root/.ipfs/repo.lock: someone else has the lock
```

### example-106-config

Arguments: `config --json Experimental.Libp2pStreamMounting true`

stderr:

```diff
- Error: lock $TMPDIR/kubo-record-repo/repo.lock: someone else has the lock
+ Error: lock /root/.ipfs/repo.lock: someone else has the lock
```

### example-107-p2p

Arguments: `p2p listen /x/test /ip4/127.0.0.1/tcp/9999`

stderr:

```diff
- Error: lock $TMPDIR/kubo-record-repo/repo.lock: someone else has the lock
+ Error: lock /root/.ipfs/repo.lock: someone else has the lock
```

### example-108-p2p

Arguments: `p2p forward /x/test /ip4/127.0.0.1/tcp/9998 '/p2p/$SERVER_ID'`

stderr:

```diff
- Error: lock $TMPDIR/kubo-record-repo/repo.lock: someone else has the lock
+ Error: lock /root/.ipfs/repo.lock: someone else has the lock
```

### example-109-p2p

Arguments: `p2p listen /x/ssh /ip4/127.0.0.1/tcp/22`

stderr:

```diff
- Error: lock $TMPDIR/kubo-record-repo/repo.lock: someone else has the lock
+ Error: lock /root/.ipfs/repo.lock: someone else has the lock
```

### example-110-p2p

Arguments: `p2p forward /x/ssh /ip4/127.0.0.1/tcp/2222 '/p2p/$SERVER_ID'`

stderr:

```diff
- Error: lock $TMPDIR/kubo-record-repo/repo.lock: someone else has the lock
+ Error: lock /root/.ipfs/repo.lock: someone else has the lock
```

### example-111-diag

Arguments: `diag healthy`

stderr:

```diff
- Error: lock $TMPDIR/kubo-record-repo/repo.lock: someone else has the lock
+ Error: lock /root/.ipfs/repo.lock: someone else has the lock
```

### example-112-swarm

Arguments: `swarm addrs autonat`

stderr:

```diff
- Error: lock $TMPDIR/kubo-record-repo/repo.lock: someone else has the lock
+ Error: lock /root/.ipfs/repo.lock: someone else has the lock
```

### example-113-config

Arguments: `config --json Provide.DHT.MaxWorkers 4`

stderr:

```diff
- Error: lock $TMPDIR/kubo-record-repo/repo.lock: someone else has the lock
+ Error: lock /root/.ipfs/repo.lock: someone else has the lock
```

### example-114-config

Arguments: `config AutoNAT.ServiceMode disabled`

stderr:

```diff
- Error: lock $TMPDIR/kubo-record-repo/repo.lock: someone else has the lock
+ Error: lock /root/.ipfs/repo.lock: someone else has the lock
```

### example-115-config

Arguments: `config --json Swarm.RelayService.Enabled false`

stderr:

```diff
- Error: lock $TMPDIR/kubo-record-repo/repo.lock: someone else has the lock
+ Error: lock /root/.ipfs/repo.lock: someone else has the lock
```

### example-117-config

Arguments: `config Plugins.Plugins.telemetry.Config.Mode off`

status:

```diff
expected exit code 0, got exit code 1
```

stderr:

```diff
+ Error: lock /root/.ipfs/repo.lock: someone else has the lock
```

### example-119-bootstrap

Arguments: `bootstrap add '/ip4/$BOOTSTRAP_PORT_4011_TCP_ADDR/tcp/$BOOTSTRAP_PORT_4011_TCP_PORT/p2p/QmNXuBh8HFsWq68Fid8dMbGNQTh7eG6hV9rr1fQyfmfomE'`

stderr:

```diff
- Error: failed to parse multiaddr "/ip4/$BOOTSTRAP_PORT_4011_TCP_ADDR/tcp/$BOOTSTRAP_PORT_4011_TCP_PORT/p2p/QmNXuBh8HFsWq68Fid8dMbGNQTh7eG6hV9rr1fQyfmfomE": invalid value "$BOOTSTRAP_PORT_4011_TCP_ADDR" for protocol ip4: failed to parse ip4 addr: $BOOTSTRAP_PORT_4011_TCP_ADDR
+ Error: lock /root/.ipfs/repo.lock: someone else has the lock
```

### example-120-bootstrap

Arguments: `bootstrap`

status:

```diff
expected exit code 0, got exit code 1
```

stdout:

```diff
- auto
```

stderr:

```diff
+ Error: lock /root/.ipfs/repo.lock: someone else has the lock
```

### example-122-files

Arguments: `files mkdir --cid-version 1 /fixtures`

status:

```diff
expected exit code 0, got exit code 1
```

### example-125-config

Arguments: `config --json Migration.DownloadSources '["http://127.0.0.1:17233"]'`

status:

```diff
expected exit code 0, got exit code 1
```

stderr:

```diff
+ Error: lock /root/.ipfs/repo.lock: someone else has the lock
```

### example-129-config

Arguments: `config profile apply local-discovery`

status:

```diff
expected exit code 0, got exit code 1
```

stdout:

```diff
- {
- "API": {"HTTPHeaders":{}},
- "Addresses": {"API":"/ip4/127.0.0.1/tcp/5101","Announce":[],"AppendAnnounce":[],"Gateway":"/ip4/127.0.0.1/tcp/8080","NoAnnounce":[],"Swarm":["/ip4/0.0.0.0/tcp/4101","/ip4/0.0.0.0/udp/4101/quic-v1"]},
- "AutoConf": {},
- "AutoNAT": {},
- "AutoTLS": {},
- "Bitswap": {},
- "Bootstrap": ["auto"],
- "DNS": {"Resolvers":{".":"auto"}},
- "Datastore": {"BlockKeyCacheSize":null,"BloomFilterSize":0,"GCPeriod":"1h","HashOnRead":false,"Spec":{"mounts":[{"mountpoint":"/blocks","path":"blocks","prefix":"flatfs.datastore","shardFunc":"/repo/flatfs/shard/v1/next-to-last/2","sync":false,"type":"flatfs"},{"compression":"none","mountpoint":"/","path":"datastore","prefix":"leveldb.datastore","type":"levelds"}],"type":"mount"},"StorageGCWatermark":90,"StorageMax":"10GB"},
- "Discovery": {"MDNS":{"Enabled":true}},
- "Experimental": {"FilestoreEnabled":false,"Libp2pStreamMounting":false,"OptimisticProvide":false,"OptimisticProvideJobsPoolSize":0,"P2pHttpProxy":false,"UrlstoreEnabled":false},
- "Gateway": {"AllowCodecConversion":null,"DeprecatedXIpfsPath":null,"DeserializedResponses":null,"DisableHTMLErrors":null,"ExposeRoutingAPI":null,"HTTPHeaders":{},"NoDNSLink":false,"NoFetch":false,"PublicGateways":null,"RootRedirect":""},
- "HTTPRetrieval": {},
- "Identity": {"PeerID":"12D3KooWJUWx3yLgxqCyiQv7vwC3S3bPvgjmHBN1qvBsYFtPp8Z2"},
- "Import": {"BatchMaxNodes":null,"BatchMaxSize":null,"CidVersion":null,"FastProvideDAG":null,"FastProvideRoot":null,"FastProvideWait":null,"HashFunction":null,"UnixFSChunker":null,"UnixFSDAGLayout":null,"UnixFSDirectoryMaxLinks":null,"UnixFSFileMaxLinks":null,"UnixFSHAMTDirectoryMaxFanout":null,"UnixFSHAMTDirectorySizeEstimation":null,"UnixFSHAMTDirectorySizeThreshold":null,"UnixFSPBNodeFieldOrder":null,"UnixFSRawLeaves":null},
- "Internal": {},
- "Ipns": {"DelegatedPublishers":["auto"],"RecordLifetime":"","RepublishPeriod":"","ResolveCacheSize":128},
- "Migration": {"DownloadSources":["http://127.0.0.1:17233"]},
- "Mounts": {"FuseAllowOther":null,"IPFS":"/ipfs","IPNS":"/ipns","MFS":"/mfs","StoreMode":null,"StoreMtime":null},
- "Peering": {"Peers":null},
- "Pinning": {"RemoteServices":{}},
- "Plugins": {"Plugins":{"telemetry":{"Config":{"Mode":"off"},"Disabled":true}}},
- "Provide": {"DHT":{}},
- "Provider": {},
- "Pubsub": {"DisableSigning":false,"Router":""},
- "Reprovider": {},
- "Routing": {"DelegatedRouters":["auto"]},
- ...
- "Version": {}
- }
(trailing newline: expected false, got true)
```

stderr:

```diff
+ Error: lock /root/.ipfs/repo.lock: someone else has the lock
```

### example-130-config

Arguments: `config profile apply test`

status:

```diff
expected exit code 0, got exit code 1
```

stdout:

```diff
- {
- "API": {"HTTPHeaders":{}},
- ...
- "AutoNAT": {},
- ...
- "Bitswap": {},
- ...
- "Datastore": {"BlockKeyCacheSize":null,"BloomFilterSize":0,"GCPeriod":"1h","HashOnRead":false,"Spec":{"mounts":[{"mountpoint":"/blocks","path":"blocks","prefix":"flatfs.datastore","shardFunc":"/repo/flatfs/shard/v1/next-to-last/2","sync":false,"type":"flatfs"},{"compression":"none","mountpoint":"/","path":"datastore","prefix":"leveldb.datastore","type":"levelds"}],"type":"mount"},"StorageGCWatermark":90,"StorageMax":"10GB"},
- ...
- "Experimental": {"FilestoreEnabled":false,"Libp2pStreamMounting":false,"OptimisticProvide":false,"OptimisticProvideJobsPoolSize":0,"P2pHttpProxy":false,"UrlstoreEnabled":false},
- "Gateway": {"AllowCodecConversion":null,"DeprecatedXIpfsPath":null,"DeserializedResponses":null,"DisableHTMLErrors":null,"ExposeRoutingAPI":null,"HTTPHeaders":{},"NoDNSLink":false,"NoFetch":false,"PublicGateways":null,"RootRedirect":""},
- "HTTPRetrieval": {},
- "Identity": {"PeerID":"12D3KooWJUWx3yLgxqCyiQv7vwC3S3bPvgjmHBN1qvBsYFtPp8Z2"},
- "Import": {"BatchMaxNodes":null,"BatchMaxSize":null,"CidVersion":null,"FastProvideDAG":null,"FastProvideRoot":null,"FastProvideWait":null,"HashFunction":null,"UnixFSChunker":null,"UnixFSDAGLayout":null,"UnixFSDirectoryMaxLinks":null,"UnixFSFileMaxLinks":null,"UnixFSHAMTDirectoryMaxFanout":null,"UnixFSHAMTDirectorySizeEstimation":null,"UnixFSHAMTDirectorySizeThreshold":null,"UnixFSPBNodeFieldOrder":null,"UnixFSRawLeaves":null},
- "Internal": {},
- ...
- "Migration": {"DownloadSources":["http://127.0.0.1:17233"]},
- "Mounts": {"FuseAllowOther":null,"IPFS":"/ipfs","IPNS":"/ipns","MFS":"/mfs","StoreMode":null,"StoreMtime":null},
- "Peering": {"Peers":null},
- "Pinning": {"RemoteServices":{}},
- "Plugins": {"Plugins":{"telemetry":{"Config":{"Mode":"off"},"Disabled":true}}},
- "Provide": {"DHT":{}},
- "Provider": {},
- "Pubsub": {"DisableSigning":false,"Router":""},
- "Reprovider": {},
- ...
- "Version": {}
- }
(trailing newline: expected false, got true)
```

stderr:

```diff
+ Error: lock /root/.ipfs/repo.lock: someone else has the lock
```

### example-132-config

Arguments: `config --json Datastore.Spec '$SPEC_NOSYNC'`

stderr:

```diff
- Error: failed to unmarshal json. invalid character '$' looking for beginning of value
+ Error: lock /root/.ipfs/repo.lock: someone else has the lock
```

### example-133-config

Arguments: `config --json Datastore.Spec '$SPEC_NEWSHARDFUN'`

stderr:

```diff
- Error: failed to unmarshal json. invalid character '$' looking for beginning of value
+ Error: lock /root/.ipfs/repo.lock: someone else has the lock
```

### example-135-config

Arguments: `config Version.AgentSuffix json-config-suffix`

status:

```diff
expected exit code 0, got exit code 1
```

stderr:

```diff
+ Error: lock /root/.ipfs/repo.lock: someone else has the lock
```

### example-139-files

Arguments: `files rm /ipfs-add-to-files`

stdout:

```diff
- "/ipfs-add-to-files: file does not exist"
```

stderr:

```diff
- Error: can't remove some files
+ Error: lock /root/.ipfs/repo.lock: someone else has the lock
```

### example-140-files

Arguments: `files rm -r --force /mfspath0`

status:

```diff
expected exit code 0, got exit code 1
```

stderr:

```diff
+ Error: lock /root/.ipfs/repo.lock: someone else has the lock
```

### example-141-files

Arguments: `files rm -r --force /mfsfile1`

status:

```diff
expected exit code 0, got exit code 1
```

stderr:

```diff
+ Error: lock /root/.ipfs/repo.lock: someone else has the lock
```

### example-142-files

Arguments: `files rm -r --force /mfsdir1`

status:

```diff
expected exit code 0, got exit code 1
```

stderr:

```diff
+ Error: lock /root/.ipfs/repo.lock: someone else has the lock
```

### example-143-files

Arguments: `files rm -r --force /mfsdir2`

status:

```diff
expected exit code 0, got exit code 1
```

stderr:

```diff
+ Error: lock /root/.ipfs/repo.lock: someone else has the lock
```

### example-144-files

Arguments: `files rm -r --force /mfsfile2`

status:

```diff
expected exit code 0, got exit code 1
```

stderr:

```diff
+ Error: lock /root/.ipfs/repo.lock: someone else has the lock
```

### example-145-files

Arguments: `files rm -r --force /mfs`

status:

```diff
expected exit code 0, got exit code 1
```

stderr:

```diff
+ Error: lock /root/.ipfs/repo.lock: someone else has the lock
```

### example-146-block

Arguments: `block rm '$EXP_HASH'`

stderr:

```diff
- Error: invalid path "$EXP_HASH": path does not have enough components
+ Error: lock /root/.ipfs/repo.lock: someone else has the lock
```

### example-149-block

Arguments: `block rm '$FILE'`

stderr:

```diff
- Error: invalid path "$FILE": path does not have enough components
+ Error: lock /root/.ipfs/repo.lock: someone else has the lock
```

### example-150-pin

Arguments: `pin add '$ID_HASH0'`

stderr:

```diff
- Error: invalid path "$ID_HASH0": path does not have enough components
+ Error: lock /root/.ipfs/repo.lock: someone else has the lock
```

### example-152-config

Arguments: `config --json Experimental.FilestoreEnabled true`

status:

```diff
expected exit code 0, got exit code 1
```

stderr:

```diff
+ Error: lock /root/.ipfs/repo.lock: someone else has the lock
```

### example-153-config

Arguments: `config Import.UnixFSChunker size-262144`

status:

```diff
expected exit code 0, got exit code 1
```

stderr:

```diff
+ Error: lock /root/.ipfs/repo.lock: someone else has the lock
```

### example-155-pin

Arguments: `pin add -r '$DIRHASH'`

stderr:

```diff
- Error: invalid path "$DIRHASH": path does not have enough components
+ Error: lock /root/.ipfs/repo.lock: someone else has the lock
```

### example-156-pin

Arguments: `pin rm -r '$DIRHASH'`

stderr:

```diff
- Error: invalid path "$DIRHASH": path does not have enough components
+ Error: lock /root/.ipfs/repo.lock: someone else has the lock
```

### example-157-block

Arguments: `block put`

status:

```diff
expected exit code 0, got exit code 1
```

stdout:

```diff
- bafkreihfsphazrk2ilejpekyltjeh5k4yvwgjuwg26ueafohqioeo3sdca
```

stderr:

```diff
+ Error: lock /root/.ipfs/repo.lock: someone else has the lock
```

### example-158-block

Arguments: `block stat '$FILE3HASH'`

stderr:

```diff
- Error: invalid path "$FILE3HASH": path does not have enough components
+ Error: lock /root/.ipfs/repo.lock: someone else has the lock
```

### example-159-block

Arguments: `block rm -f '$HASH' '$RANDOMHASH' '$HASH2'`

stderr:

```diff
- Error: invalid path "$HASH": path does not have enough components
+ Error: lock /root/.ipfs/repo.lock: someone else has the lock
```

### example-160-dag

Arguments: `dag stat '$OUTPUT'`

stderr:

```diff
- Error: invalid path "$OUTPUT": path does not have enough components
+ Error: lock /root/.ipfs/repo.lock: someone else has the lock
```

### example-161-object

Arguments: `object patch '$EMPTY_UNIXFS_FILE' add-link --allow-non-unixfs foo '$EMPTY_UNIXFS_DIR'`

stderr:

```diff
- Error: invalid path "$EMPTY_UNIXFS_FILE": path does not have enough components
+ Error: lock /root/.ipfs/repo.lock: someone else has the lock
```

### example-162-object

Arguments: `object patch '$EMPTY_HAMT' add-link --allow-non-unixfs foo '$EMPTY_UNIXFS_DIR'`

stderr:

```diff
- Error: invalid path "$EMPTY_HAMT": path does not have enough components
+ Error: lock /root/.ipfs/repo.lock: someone else has the lock
```

### example-163-object

Arguments: `object patch '$DAGPB_WITH_LINK' rm-link --allow-non-unixfs foo`

stderr:

```diff
- Error: invalid path "$DAGPB_WITH_LINK": path does not have enough components
+ Error: lock /root/.ipfs/repo.lock: someone else has the lock
```

### example-164-object

Arguments: `object patch '$FILE_WITH_LINK' rm-link --allow-non-unixfs foo`

stderr:

```diff
- Error: invalid path "$FILE_WITH_LINK": path does not have enough components
+ Error: lock /root/.ipfs/repo.lock: someone else has the lock
```

### example-165-object

Arguments: `object patch '$HAMT_WITH_LINK' rm-link --allow-non-unixfs foo`

stderr:

```diff
- Error: invalid path "$HAMT_WITH_LINK": path does not have enough components
+ Error: lock /root/.ipfs/repo.lock: someone else has the lock
```

### example-166-pin

Arguments: `pin add '$IPLDHASH'`

stderr:

```diff
- Error: invalid path "$IPLDHASH": path does not have enough components
+ Error: lock /root/.ipfs/repo.lock: someone else has the lock
```

### example-167-pin

Arguments: `pin add '$IPLDPBHASH'`

stderr:

```diff
- Error: invalid path "$IPLDPBHASH": path does not have enough components
+ Error: lock /root/.ipfs/repo.lock: someone else has the lock
```

### example-168-pin

Arguments: `pin add '$IPLDCBORHASH'`

stderr:

```diff
- Error: invalid path "$IPLDCBORHASH": path does not have enough components
+ Error: lock /root/.ipfs/repo.lock: someone else has the lock
```

### example-169-pin

Arguments: `pin add '$IPLDJSONHASH'`

stderr:

```diff
- Error: invalid path "$IPLDJSONHASH": path does not have enough components
+ Error: lock /root/.ipfs/repo.lock: someone else has the lock
```

### example-173-config

Arguments: `config Swarm.ResourceMgr.MaxMemory 4GB`

status:

```diff
expected exit code 0, got exit code 1
```

stderr:

```diff
+ Error: lock /root/.ipfs/repo.lock: someone else has the lock
```

### example-175-config

Arguments: `config Addresses.API '/unix/$SOCKDIR/sock'`

status:

```diff
expected exit code 0, got exit code 1
```

stderr:

```diff
+ Error: lock /root/.ipfs/repo.lock: someone else has the lock
```

### example-176-repo

Arguments: `repo gc`

status:

```diff
expected exit code 0, got exit code 1
```

stderr:

```diff
+ Error: lock /root/.ipfs/repo.lock: someone else has the lock
```

### example-177-pin

Arguments: `pin add '$HASH'`

stderr:

```diff
- Error: invalid path "$HASH": path does not have enough components
+ Error: lock /root/.ipfs/repo.lock: someone else has the lock
```

### example-178-pin

Arguments: `pin rm '$HASH'`

stderr:

```diff
- Error: invalid path "$HASH": path does not have enough components
+ Error: lock /root/.ipfs/repo.lock: someone else has the lock
```

### example-179-pin

Arguments: `pin add -r '$HASH'`

stderr:

```diff
- Error: invalid path "$HASH": path does not have enough components
+ Error: lock /root/.ipfs/repo.lock: someone else has the lock
```

### example-180-pin

Arguments: `pin add -r=false '$HASH'`

stderr:

```diff
- Error: invalid path "$HASH": path does not have enough components
+ Error: lock /root/.ipfs/repo.lock: someone else has the lock
```

### example-181-config

Arguments: `config Datastore.StorageMax ''`

status:

```diff
expected exit code 0, got exit code 1
```

stderr:

```diff
+ Error: lock /root/.ipfs/repo.lock: someone else has the lock
```

### example-182-config

Arguments: `config Datastore.StorageMax`

status:

```diff
expected exit code 0, got exit code 1
```

stderr:

```diff
+ Error: lock /root/.ipfs/repo.lock: someone else has the lock
```

### example-183-config

Arguments: `config --bool Datastore.HashOnRead true`

status:

```diff
expected exit code 0, got exit code 1
```

stderr:

```diff
+ Error: lock /root/.ipfs/repo.lock: someone else has the lock
```

### example-184-repo

Arguments: `repo verify`

status:

```diff
expected exit code 0, got exit code 1
```

stdout:

```diff
- 1 blocks processed.2 blocks processed.verify complete, all blocks validated.
```

stderr:

```diff
+ Error: lock /root/.ipfs/repo.lock: someone else has the lock
```

### example-186-pin

Arguments: `pin rm '$HASH1'`

stderr:

```diff
- Error: invalid path "$HASH1": path does not have enough components
+ Error: lock /root/.ipfs/repo.lock: someone else has the lock
```

### example-187-pin

Arguments: `pin rm '$HASH2'`

stderr:

```diff
- Error: invalid path "$HASH2": path does not have enough components
+ Error: lock /root/.ipfs/repo.lock: someone else has the lock
```

### example-189-config

Arguments: `config --json Gateway.HTTPHeaders.Access-Control-Allow-Origin '["localhost"]'`

status:

```diff
expected exit code 0, got exit code 1
```

stderr:

```diff
+ Error: lock /root/.ipfs/repo.lock: someone else has the lock
```

### example-190-files

Arguments: `files mkdir /t0114/`

status:

```diff
expected exit code 0, got exit code 1
```

### example-191-files

Arguments: `files cp '/ipfs/${CIDv1}' /t0114/`

stderr:

```diff
- Error: cp: cannot get node from path /ipfs/${CIDv1}: file does not exist
+ Error: lock /root/.ipfs/repo.lock: someone else has the lock
```

### example-192-files

Arguments: `files cp '/ipfs/${CIDv0}' /t0114/`

stderr:

```diff
- Error: cp: cannot get node from path /ipfs/${CIDv0}: file does not exist
+ Error: lock /root/.ipfs/repo.lock: someone else has the lock
```

### example-193-files

Arguments: `files cp '/ipfs/${CIDv0to1}' /t0114/`

stderr:

```diff
- Error: cp: cannot get node from path /ipfs/${CIDv0to1}: file does not exist
+ Error: lock /root/.ipfs/repo.lock: someone else has the lock
```

### example-194-files

Arguments: `files cp '/ipfs/${DIR_CID}' /t0114/`

stderr:

```diff
- Error: cp: cannot get node from path /ipfs/${DIR_CID}: file does not exist
+ Error: lock /root/.ipfs/repo.lock: someone else has the lock
```

### example-195-files

Arguments: `files cp '/ipfs/${CIDv1_TOO_LONG}' /t0114/`

stderr:

```diff
- Error: cp: cannot get node from path /ipfs/${CIDv1_TOO_LONG}: file does not exist
+ Error: lock /root/.ipfs/repo.lock: someone else has the lock
```

### example-196-name

Arguments: `name publish --key '${KEY_NAME}' --allow-offline -Q --ttl=876600h --lifetime=876600h '/ipfs/$CIDv1'`

stderr:

```diff
- Error: invalid path "/ipfs/$CIDv1": invalid cid: selected encoding not supported
+ Error: lock /root/.ipfs/repo.lock: someone else has the lock
```

### example-198-config

Arguments: `config --json Gateway.PublicGateways '{}'`

status:

```diff
expected exit code 0, got exit code 1
```

stderr:

```diff
+ Error: lock /root/.ipfs/repo.lock: someone else has the lock
```

### example-200-name

Arguments: `name publish --key cache_test_key --allow-offline -Q --ttl=876600h --lifetime=876600h '/ipfs/$ROOT1_CID'`

stderr:

```diff
- Error: invalid path "/ipfs/$ROOT1_CID": invalid cid: selected encoding not supported
+ Error: lock /root/.ipfs/repo.lock: someone else has the lock
```

### example-204-config

Arguments: `config --json Swarm.ResourceMgr.Enabled true`

status:

```diff
expected exit code 0, got exit code 1
```

stderr:

```diff
+ Error: lock /root/.ipfs/repo.lock: someone else has the lock
```

### example-205-config

Arguments: `config Discovery.MDNS.Enabled false --json`

status:

```diff
expected exit code 0, got exit code 1
```

stderr:

```diff
+ Error: lock /root/.ipfs/repo.lock: someone else has the lock
```

### example-206-config

Arguments: `config --json Addresses.Announce '$announceCfg'`

stderr:

```diff
- Error: failed to unmarshal json. invalid character '$' looking for beginning of value
+ Error: lock /root/.ipfs/repo.lock: someone else has the lock
```

### example-207-config

Arguments: `config --json Addresses.AppendAnnounce '$appendAnnounceCfg'`

stderr:

```diff
- Error: failed to unmarshal json. invalid character '$' looking for beginning of value
+ Error: lock /root/.ipfs/repo.lock: someone else has the lock
```

### example-208-config

Arguments: `config --json Addresses.NoAnnounce '$noAnnounceCfg'`

stderr:

```diff
- Error: failed to unmarshal json. invalid character '$' looking for beginning of value
+ Error: lock /root/.ipfs/repo.lock: someone else has the lock
```

### example-209-swarm

Arguments: `swarm peering ls`

status:

```diff
expected exit code 0, got exit code 1
```

stderr:

```diff
+ Error: lock /root/.ipfs/repo.lock: someone else has the lock
```

### example-211-swarm

Arguments: `swarm peering rm '${peeringID}'`

stderr:

```diff
- Error: failed to parse peer ID: invalid cid: selected encoding not supported
+ Error: lock /root/.ipfs/repo.lock: someone else has the lock
```

### example-212-swarm

Arguments: `swarm filters rm all`

status:

```diff
expected exit code 0, got exit code 1
```

stderr:

```diff
+ Error: lock /root/.ipfs/repo.lock: someone else has the lock
```

### example-213-swarm

Arguments: `swarm filters add '$AF1' '$AF2' '$AF3'`

stderr:

```diff
- Error: invalid multiaddr-filter format
+ Error: lock /root/.ipfs/repo.lock: someone else has the lock
```

### example-214-swarm

Arguments: `swarm filters rm '$AF2' '$AF3'`

stderr:

```diff
- Error: invalid multiaddr-filter format
+ Error: lock /root/.ipfs/repo.lock: someone else has the lock
```

### example-215-swarm

Arguments: `swarm filters add '$AF4' '$AF2'`

stderr:

```diff
- Error: invalid multiaddr-filter format
+ Error: lock /root/.ipfs/repo.lock: someone else has the lock
```

### example-216-swarm

Arguments: `swarm filters rm '$AF1' '$AF2' '$AF4'`

stderr:

```diff
- Error: invalid multiaddr-filter format
+ Error: lock /root/.ipfs/repo.lock: someone else has the lock
```

### example-217-config

Arguments: `config --json Swarm.AddrFilters '["$AF1", "$AF4"]'`

status:

```diff
expected exit code 0, got exit code 1
```

stderr:

```diff
+ Error: lock /root/.ipfs/repo.lock: someone else has the lock
```

### example-218-diag

Arguments: `diag profile --profile-time=1s -o test-profile.zip`

status:

```diff
expected exit code 0, got exit code 1
```

stdout:

```diff
- Wrote profiles to: test-profile.zip
```

stderr:

```diff
+ Error: command must be run on the daemon: [diag profile]
```

file test-profile.zip:

```diff
not written
```

### example-219-diag

Arguments: `diag profile --collectors version,goroutines-stack -o test-profile-small.zip`

status:

```diff
expected exit code 0, got exit code 1
```

stdout:

```diff
- Wrote profiles to: test-profile-small.zip
```

stderr:

```diff
+ Error: command must be run on the daemon: [diag profile]
```

file test-profile-small.zip:

```diff
not written
```

### example-220-name

Arguments: `name publish '--key=$key' --ttl=0s --allow-offline '$ref'`

stderr:

```diff
- Error: invalid path "$ref": path does not have enough components
+ Error: lock /root/.ipfs/repo.lock: someone else has the lock
```

### example-221-key

Arguments: `key rm key_rsa`

stderr:

```diff
- Error: no key named key_rsa was found
+ Error: lock /root/.ipfs/repo.lock: someone else has the lock
```

### example-222-key

Arguments: `key rm key_ed25519`

stderr:

```diff
- Error: no key named key_ed25519 was found
+ Error: lock /root/.ipfs/repo.lock: someone else has the lock
```

### example-223-key

Arguments: `key rm restricted-type`

stderr:

```diff
- Error: no key named restricted-type was found
+ Error: lock /root/.ipfs/repo.lock: someone else has the lock
```

### example-224-key

Arguments: `key gen quxel`

status:

```diff
expected exit code 0, got exit code 1
```

### example-225-key

Arguments: `key rm generated_rsa_key`

stderr:

```diff
- Error: no key named generated_rsa_key was found
+ Error: lock /root/.ipfs/repo.lock: someone else has the lock
```

### example-226-key

Arguments: `key rename generated_ed25519_key fooed`

stderr:

```diff
- Error: no key named generated_ed25519_key was found
+ Error: lock /root/.ipfs/repo.lock: someone else has the lock
```

### example-227-config

Arguments: `config --json AutoConf.Enabled false`

status:

```diff
expected exit code 0, got exit code 1
```

stderr:

```diff
+ Error: lock /root/.ipfs/repo.lock: someone else has the lock
```

### example-228-config

Arguments: `config AutoNAT.ServiceMode enabled`

status:

```diff
expected exit code 0, got exit code 1
```

stderr:

```diff
+ Error: lock /root/.ipfs/repo.lock: someone else has the lock
```

### example-231-files

Arguments: `files rm -r /foo`

stdout:

```diff
- "/foo: file does not exist"
```

stderr:

```diff
- Error: can't remove some files
+ Error: lock /root/.ipfs/repo.lock: someone else has the lock
```

### example-233-files

Arguments: `files stat '/ipfs/$DIR1'`

stderr:

```diff
- Error: file does not exist
+ Error: lock /root/.ipfs/repo.lock: someone else has the lock
```

### example-234-files

Arguments: `files cp '/ipfs/$FILE1' /cats/file1`

stderr:

```diff
- Error: cp: cannot get node from path /ipfs/$FILE1: file does not exist
+ Error: lock /root/.ipfs/repo.lock: someone else has the lock
```

### example-235-files

Arguments: `files cp '/ipfs/$FILE2' /file2`

stderr:

```diff
- Error: cp: cannot get node from path /ipfs/$FILE2: file does not exist
+ Error: lock /root/.ipfs/repo.lock: someone else has the lock
```

### example-237-files

Arguments: `files cp '/ipfs/$FILE3' /cats/this/is/a/dir/file3`

stderr:

```diff
- Error: cp: cannot get node from path /ipfs/$FILE3: file does not exist
+ Error: lock /root/.ipfs/repo.lock: someone else has the lock
```

### example-238-files

Arguments: `files cp -p '/ipfs/$FILE3' /cats/some/other/dir/file3`

stderr:

```diff
- Error: cp: cannot get node from path /ipfs/$FILE3: file does not exist
+ Error: lock /root/.ipfs/repo.lock: someone else has the lock
```

### example-239-files

Arguments: `files rm -r /cats/some`

stdout:

```diff
- "/cats/some: file does not exist"
```

stderr:

```diff
- Error: can't remove some files
+ Error: lock /root/.ipfs/repo.lock: someone else has the lock
```

### example-240-files

Arguments: `files rm /cats/this/is/a/dir/file3`

stdout:

```diff
- "/cats/this/is/a/dir/file3: file does not exist"
```

stderr:

```diff
- Error: can't remove some files
+ Error: lock /root/.ipfs/repo.lock: someone else has the lock
```

### example-241-files

Arguments: `files rm -r /cats/this/is/a/dir`

stdout:

```diff
- "/cats/this/is/a/dir: file does not exist"
```

stderr:

```diff
- Error: can't remove some files
+ Error: lock /root/.ipfs/repo.lock: someone else has the lock
```

### example-242-files

Arguments: `files rm /file2`

stdout:

```diff
- "/file2: file does not exist"
```

stderr:

```diff
- Error: can't remove some files
+ Error: lock /root/.ipfs/repo.lock: someone else has the lock
```

### example-246-files

Arguments: `files rm /fun`

stdout:

```diff
- "/fun: file does not exist"
```

stderr:

```diff
- Error: can't remove some files
+ Error: lock /root/.ipfs/repo.lock: someone else has the lock
```

### example-248-files

Arguments: `files flush /`

status:

```diff
expected exit code 0, got exit code 1
```

stdout:

```diff
- {"Cid":"QmWJEqrqGM5ANvKjAPZuySXcoDjL7BeGfptN4hbJVJDBAS"}
```

stderr:

```diff
+ Error: lock /root/.ipfs/repo.lock: someone else has the lock
```

### example-249-files

Arguments: `files mv /cats/this/is /cats/`

stderr:

```diff
- Error: file does not exist
+ Error: resource temporarily unavailable
```

### example-250-files

Arguments: `files mv /cats/is /`

stderr:

```diff
  Error: file does not exist
+ 2026-11-23T04:38:43.884Z	ERROR	flatfs	go-ds-flatfs@v0.6.1/flatfs.go:913	could not store final value of disk usage to file, future estimates may be inaccurate
```

### example-251-files

Arguments: `files mv /is /cats`

stderr:

```diff
- Error: file does not exist
+ Error: resource temporarily unavailable
```

### example-252-files

Arguments: `files rm -r /cats`

stdout:

```diff
- "/cats: file does not exist"
```

stderr:

```diff
- Error: can't remove some files
+ Error: resource temporarily unavailable
```

### example-255-files

Arguments: `files rm /cats`

stdout:

```diff
- "/cats: file does not exist"
```

stderr:

```diff
- Error: can't remove some files
+ Error: resource temporarily unavailable
```

### example-257-files

Arguments: `files rm -r /flushed`

stdout:

```diff
- "/flushed: file does not exist"
```

stderr:

```diff
- Error: can't remove some files
+ Error: lock /root/.ipfs/repo.lock: someone else has the lock
```

### example-258-files

Arguments: `files rm -r /test_dir`

stdout:

```diff
- "/test_dir: file does not exist"
```

stderr:

```diff
- Error: can't remove some files
+ Error: resource temporarily unavailable
```

### example-260-files

Arguments: `files cp /test_file /test_dir`

stderr:

```diff
- Error: cp: cannot get node from path /test_file: file does not exist
+ Error: lock /root/.ipfs/repo.lock: someone else has the lock
```

### example-261-files

Arguments: `files rm -r /test_file`

stdout:

```diff
- "/test_file: file does not exist"
```

stderr:

```diff
- Error: can't remove some files
+ Error: resource temporarily unavailable
```

### example-263-files

Arguments: `files cp /foobar /adir/`

stderr:

```diff
- Error: cp: cannot get node from path /foobar: file does not exist
+ Error: resource temporarily unavailable
```

### example-264-files

Arguments: `files rm -r /foobar /adir /parents`

stdout:

```diff
- "/foobar: file does not exist"
- "/adir: file does not exist"
- "/parents: file does not exist"
```

stderr:

```diff
- Error: can't remove some files
+ Error: resource temporarily unavailable
```

### example-265-files

Arguments: `files rm /file_one /file_two`

stdout:

```diff
- "/file_one: file does not exist"
- "/file_two: file does not exist"
```

stderr:

```diff
- Error: can't remove some files
+ Error: lock /root/.ipfs/repo.lock: someone else has the lock
```

### example-266-files

Arguments: `files rm --force /nonexistent`

status:

```diff
expected exit code 0, got exit code 1
```

stderr:

```diff
+ Error: resource temporarily unavailable
```

### example-267-files

Arguments: `files rm --force /deeply/nonexistent`

status:

```diff
expected exit code 0, got exit code 1
```

stderr:

```diff
+ Error: resource temporarily unavailable
```

### example-268-files

Arguments: `files rm -r /chcid-test`

stdout:

```diff
- "/chcid-test: file does not exist"
```

stderr:

```diff
- Error: can't remove some files
+ Error: resource temporarily unavailable
```

### example-269-config

Arguments: `config --json Import.CidVersion 1`

status:

```diff
expected exit code 0, got exit code 1
```

stderr:

```diff
+ Error: resource temporarily unavailable
```

### example-270-config

Arguments: `config Import.HashFunction blake2b-256`

status:

```diff
expected exit code 0, got exit code 1
```

stderr:

```diff
+ Error: resource temporarily unavailable
```

### example-271-config

Arguments: `config --json Import.HashFunction null`

status:

```diff
expected exit code 0, got exit code 1
```

stderr:

```diff
+ Error: lock /root/.ipfs/repo.lock: someone else has the lock
```

### example-272-config

Arguments: `config --json Import.CidVersion 0`

status:

```diff
expected exit code 0, got exit code 1
```

stderr:

```diff
+ Error: lock /root/.ipfs/repo.lock: someone else has the lock
```

### example-273-config

Arguments: `config --json Import.UnixFSHAMTDirectorySizeThreshold '"1B"'`

status:

```diff
expected exit code 0, got exit code 1
```

stderr:

```diff
+ Error: resource temporarily unavailable
```

### example-274-config

Arguments: `config --json Import.UnixFSHAMTDirectorySizeThreshold null`

status:

```diff
expected exit code 0, got exit code 1
```

stderr:

```diff
+ Error: lock /root/.ipfs/repo.lock: someone else has the lock
```

### example-275-files

Arguments: `files cp '/ipfs/$HASH' /file`

stderr:

```diff
- Error: cp: cannot get node from path /ipfs/$HASH: file does not exist
+ Error: resource temporarily unavailable
```

### example-276-cat

Arguments: `cat QmVib14uvPnCP73XaCDpwugRuwfTsVbGyWbatHAmLSdZUS`

status:

```diff
expected exit code 0, got exit code 1
```

stdout:

```diff
- hello world
```

stderr:

```diff
+ Error: resource temporarily unavailable
```

### example-277-pin

Arguments: `pin rm '$ADIR_HASH'`

stderr:

```diff
- Error: invalid path "$ADIR_HASH": path does not have enough components
+ Error: resource temporarily unavailable
```

### example-278-dag

Arguments: `dag get '$ADIR_HASH'`

stderr:

```diff
- Error: invalid path "$ADIR_HASH": path does not have enough components
+ Error: resource temporarily unavailable
```

### example-279-cat

Arguments: `cat '$FILE_UNPINNED'`

stderr:

```diff
- Error: invalid path "$FILE_UNPINNED": path does not have enough components
+ Error: resource temporarily unavailable
```

### example-280-config

Arguments: `config --json Import.UnixFSHAMTDirectorySizeThreshold '"1G"'`

status:

```diff
expected exit code 0, got exit code 1
```

stderr:

```diff
+ Error: resource temporarily unavailable
```

### example-281-block

Arguments: `block rm '/ipld/$largeSHA3dir/Links/0/Hash'`

stderr:

```diff
- Error: invalid path "/ipld/$largeSHA3dir/Links/0/Hash": invalid cid: selected encoding not supported
+ Error: lock /root/.ipfs/repo.lock: someone else has the lock
```

### example-282-config

Arguments: `config --json Experimental.UrlstoreEnabled true`

status:

```diff
expected exit code 0, got exit code 1
```

stderr:

```diff
+ Error: resource temporarily unavailable
```

### example-283-block

Arguments: `block stat '$AHASHv1'`

stderr:

```diff
- Error: invalid path "$AHASHv1": path does not have enough components
+ Error: lock /root/.ipfs/repo.lock: someone else has the lock
```

### example-284-block

Arguments: `block stat '$AHASHv0'`

stderr:

```diff
- Error: invalid path "$AHASHv0": path does not have enough components
+ Error: lock /root/.ipfs/repo.lock: someone else has the lock
```

### example-287-id

Arguments: `id`

stdout:

```diff
  {
- 	"ID": "12D3KooWJUWx3yLgxqCyiQv7vwC3S3bPvgjmHBN1qvBsYFtPp8Z2",
- 	"PublicKey": "CAESIICjfrursq/Md3vi7K4wgyjICMvH9U2cv25ta5I3puXV",
- 	"Addresses": [
- 		"/ip4/127.0.0.1/tcp/4101/p2p/12D3KooWJUWx3yLgxqCyiQv7vwC3S3bPvgjmHBN1qvBsYFtPp8Z2",
- 		"/ip4/127.0.0.1/udp/4101/quic-v1/p2p/12D3KooWJUWx3yLgxqCyiQv7vwC3S3bPvgjmHBN1qvBsYFtPp8Z2",
- 		"/ip4/172.17.0.5/tcp/4101/p2p/12D3KooWJUWx3yLgxqCyiQv7vwC3S3bPvgjmHBN1qvBsYFtPp8Z2",
- 		"/ip4/172.17.0.5/udp/4101/quic-v1/p2p/12D3KooWJUWx3yLgxqCyiQv7vwC3S3bPvgjmHBN1qvBsYFtPp8Z2",
- 		"/ip4/67.2.183.12/tcp/4101/p2p/12D3KooWJUWx3yLgxqCyiQv7vwC3S3bPvgjmHBN1qvBsYFtPp8Z2",
- 		"/ip4/67.2.183.12/udp/4101/quic-v1/p2p/12D3KooWJUWx3yLgxqCyiQv7vwC3S3bPvgjmHBN1qvBsYFtPp8Z2"
- 	],
+ 	"ID": "12D3KooWRJkPJiHrZwsJf1igkaQM6HrjMD8LaVNFfY3846u6uwde",
+ 	"PublicKey": "CAESIOYkr9nkY0Ua9IA7HHpyQvVNXBlk1l7sTMRJ93ldXEmV",
+ 	"Addresses": null,
  	"AgentVersion": "kubo/0.43.1",
- 	"Protocols": [
- 		"/ipfs/bitswap",
- 		"/ipfs/bitswap/1.0.0",
- 		"/ipfs/bitswap/1.1.0",
- 		"/ipfs/bitswap/1.2.0",
- 		"/ipfs/id/1.0.0",
- 		"/ipfs/id/push/1.0.0",
- 		"/ipfs/lan/kad/1.0.0",
- 		"/ipfs/ping/1.0.0",
- 		"/libp2p/autonat/1.0.0",
- 		"/libp2p/autonat/2/dial-back",
- 		"/libp2p/autonat/2/dial-request",
- 		"/libp2p/circuit/relay/0.2.0/stop",
- 		"/libp2p/dcutr",
- 		"/x/"
- 	]
+ 	"Protocols": null
  }
  
```

### example-288-config

Arguments: `config --json Plugins.Plugins.test-plugin.Disabled true`

status:

```diff
expected exit code 0, got exit code 1
```

stderr:

```diff
+ Error: lock /root/.ipfs/repo.lock: someone else has the lock
```

### example-289-config

Arguments: `config --json Plugins.Plugins.test-plugin.Disabled false`

status:

```diff
expected exit code 0, got exit code 1
```

stderr:

```diff
+ Error: lock /root/.ipfs/repo.lock: someone else has the lock
```

### example-290-config

Arguments: `config Plugins.Plugins.test-plugin.Config foobar`

status:

```diff
expected exit code 0, got exit code 1
```

stderr:

```diff
+ Error: lock /root/.ipfs/repo.lock: someone else has the lock
```

### example-292-config

Arguments: `config --json API.HTTPHeaders.Access-Control-Allow-Headers '[\"X-Requested-With\"]'`

stderr:

```diff
- Error: failed to unmarshal json. invalid character '\\' looking for beginning of value
+ Error: lock /root/.ipfs/repo.lock: someone else has the lock
```

### trap-001-config

Arguments: `config --json 'héllo wörld' '["/ip4/0.0.0.0/tcp/4101","/ip4/0.0.0.0/udp/4101/quic-v1"]'`

stderr:

```diff
- Error: failed to set config value: héllo wörld not found (maybe use --json?)
+ Error: lock /root/.ipfs/repo.lock: someone else has the lock
```

### trap-002-config

Arguments: `config --json '👍🏽 thumbs' '["/ip4/0.0.0.0/tcp/4101","/ip4/0.0.0.0/udp/4101/quic-v1"]'`

stderr:

```diff
- Error: failed to set config value: 👍🏽 thumbs not found (maybe use --json?)
+ Error: lock /root/.ipfs/repo.lock: someone else has the lock
```

### trap-003-config

Arguments: `config --json 日本語 '["/ip4/0.0.0.0/tcp/4101","/ip4/0.0.0.0/udp/4101/quic-v1"]'`

stderr:

```diff
- Error: failed to set config value: 日本語 not found (maybe use --json?)
+ Error: lock /root/.ipfs/repo.lock: someone else has the lock
```

### trap-004-config

Arguments: `config --json '' '["/ip4/0.0.0.0/tcp/4101","/ip4/0.0.0.0/udp/4101/quic-v1"]'`

stderr:

```diff
- Error: failed to set config value:  not found (maybe use --json?)
+ Error: lock /root/.ipfs/repo.lock: someone else has the lock
```

### trap-005-config

Arguments: `config --json 'é' '["/ip4/0.0.0.0/tcp/4101","/ip4/0.0.0.0/udp/4101/quic-v1"]'`

stderr:

```diff
- Error: failed to set config value: é not found (maybe use --json?)
+ Error: lock /root/.ipfs/repo.lock: someone else has the lock
```

### trap-006-config

Arguments: `config --json İstanbul '["/ip4/0.0.0.0/tcp/4101","/ip4/0.0.0.0/udp/4101/quic-v1"]'`

stderr:

```diff
- Error: failed to set config value: İstanbul not found (maybe use --json?)
+ Error: lock /root/.ipfs/repo.lock: someone else has the lock
```

### trap-007-config

Arguments: `config --json straße '["/ip4/0.0.0.0/tcp/4101","/ip4/0.0.0.0/udp/4101/quic-v1"]'`

stderr:

```diff
- Error: failed to set config value: straße not found (maybe use --json?)
+ Error: lock /root/.ipfs/repo.lock: someone else has the lock
```

### trap-008-config

Arguments: `config --json 'ılık ırmak' '["/ip4/0.0.0.0/tcp/4101","/ip4/0.0.0.0/udp/4101/quic-v1"]'`

stderr:

```diff
- Error: failed to set config value: ılık ırmak not found (maybe use --json?)
+ Error: lock /root/.ipfs/repo.lock: someone else has the lock
```

### trap-009-config

Arguments: `config --json '👨‍👩‍👧 family' '["/ip4/0.0.0.0/tcp/4101","/ip4/0.0.0.0/udp/4101/quic-v1"]'`

stderr:

```diff
- Error: failed to set config value: 👨‍👩‍👧 family not found (maybe use --json?)
+ Error: lock /root/.ipfs/repo.lock: someone else has the lock
```

### trap-010-config

Arguments: `config --json 'a b' '["/ip4/0.0.0.0/tcp/4101","/ip4/0.0.0.0/udp/4101/quic-v1"]'`

stderr:

```diff
- Error: failed to set config value: a b not found (maybe use --json?)
+ Error: lock /root/.ipfs/repo.lock: someone else has the lock
```

### trap-011-config

Arguments: `config --json Addresses.Swarm 'héllo wörld'`

stderr:

```diff
- Error: failed to unmarshal json. invalid character 'h' looking for beginning of value
+ Error: lock /root/.ipfs/repo.lock: someone else has the lock
```

### trap-012-config

Arguments: `config --json Addresses.Swarm '👍🏽 thumbs'`

stderr:

```diff
- Error: failed to unmarshal json. invalid character 'ð' looking for beginning of value
+ Error: lock /root/.ipfs/repo.lock: someone else has the lock
```

### trap-013-config

Arguments: `config --json Addresses.Swarm 日本語`

stderr:

```diff
- Error: failed to unmarshal json. invalid character 'æ' looking for beginning of value
+ Error: lock /root/.ipfs/repo.lock: someone else has the lock
```

### trap-014-config

Arguments: `config --json Addresses.Swarm ''`

stderr:

```diff
- Error: failed to unmarshal json. unexpected end of JSON input
+ Error: lock /root/.ipfs/repo.lock: someone else has the lock
```

### trap-015-config

Arguments: `config --json Addresses.Swarm 'é'`

stderr:

```diff
- Error: failed to unmarshal json. invalid character 'e' looking for beginning of value
+ Error: lock /root/.ipfs/repo.lock: someone else has the lock
```

### trap-016-config

Arguments: `config --json Addresses.Swarm İstanbul`

stderr:

```diff
- Error: failed to unmarshal json. invalid character 'Ä' looking for beginning of value
+ Error: lock /root/.ipfs/repo.lock: someone else has the lock
```

### trap-017-config

Arguments: `config --json Addresses.Swarm straße`

stderr:

```diff
- Error: failed to unmarshal json. invalid character 's' looking for beginning of value
+ Error: lock /root/.ipfs/repo.lock: someone else has the lock
```

### trap-018-config

Arguments: `config --json Addresses.Swarm 'ılık ırmak'`

stderr:

```diff
- Error: failed to unmarshal json. invalid character 'Ä' looking for beginning of value
+ Error: lock /root/.ipfs/repo.lock: someone else has the lock
```

### trap-019-config

Arguments: `config --json Addresses.Swarm '👨‍👩‍👧 family'`

stderr:

```diff
- Error: failed to unmarshal json. invalid character 'ð' looking for beginning of value
+ Error: lock /root/.ipfs/repo.lock: someone else has the lock
```

### trap-020-config

Arguments: `config --json Addresses.Swarm 'a b'`

stderr:

```diff
- Error: failed to unmarshal json. invalid character 'a' looking for beginning of value
+ Error: lock /root/.ipfs/repo.lock: someone else has the lock
```

### trap-021-config

Arguments: `config 'héllo wörld' /ip4/127.0.0.1/tcp/5101`

stderr:

```diff
- Error: failed to set config value: héllo wörld not found (maybe use --json?)
+ Error: lock /root/.ipfs/repo.lock: someone else has the lock
```

### trap-022-config

Arguments: `config '👍🏽 thumbs' /ip4/127.0.0.1/tcp/5101`

stderr:

```diff
- Error: failed to set config value: 👍🏽 thumbs not found (maybe use --json?)
+ Error: lock /root/.ipfs/repo.lock: someone else has the lock
```

### trap-023-config

Arguments: `config 日本語 /ip4/127.0.0.1/tcp/5101`

stderr:

```diff
- Error: failed to set config value: 日本語 not found (maybe use --json?)
+ Error: lock /root/.ipfs/repo.lock: someone else has the lock
```

### trap-024-config

Arguments: `config '' /ip4/127.0.0.1/tcp/5101`

stderr:

```diff
- Error: failed to set config value:  not found (maybe use --json?)
+ Error: lock /root/.ipfs/repo.lock: someone else has the lock
```

### trap-025-config

Arguments: `config 'é' /ip4/127.0.0.1/tcp/5101`

stderr:

```diff
- Error: failed to set config value: é not found (maybe use --json?)
+ Error: lock /root/.ipfs/repo.lock: someone else has the lock
```

### trap-026-config

Arguments: `config İstanbul /ip4/127.0.0.1/tcp/5101`

stderr:

```diff
- Error: failed to set config value: İstanbul not found (maybe use --json?)
+ Error: lock /root/.ipfs/repo.lock: someone else has the lock
```

### trap-027-config

Arguments: `config straße /ip4/127.0.0.1/tcp/5101`

stderr:

```diff
- Error: failed to set config value: straße not found (maybe use --json?)
+ Error: lock /root/.ipfs/repo.lock: someone else has the lock
```

### trap-028-config

Arguments: `config 'ılık ırmak' /ip4/127.0.0.1/tcp/5101`

stderr:

```diff
- Error: failed to set config value: ılık ırmak not found (maybe use --json?)
+ Error: lock /root/.ipfs/repo.lock: someone else has the lock
```

### trap-029-config

Arguments: `config '👨‍👩‍👧 family' /ip4/127.0.0.1/tcp/5101`

stderr:

```diff
- Error: failed to set config value: 👨‍👩‍👧 family not found (maybe use --json?)
+ Error: lock /root/.ipfs/repo.lock: someone else has the lock
```

### trap-030-config

Arguments: `config 'a b' /ip4/127.0.0.1/tcp/5101`

stderr:

```diff
- Error: failed to set config value: a b not found (maybe use --json?)
+ Error: lock /root/.ipfs/repo.lock: someone else has the lock
```

### trap-031-config

Arguments: `config Addresses.API 'héllo wörld'`

status:

```diff
expected exit code 0, got exit code 1
```

stderr:

```diff
+ Error: lock /root/.ipfs/repo.lock: someone else has the lock
```

### trap-032-config

Arguments: `config Addresses.API '👍🏽 thumbs'`

status:

```diff
expected exit code 0, got exit code 1
```

stderr:

```diff
+ Error: lock /root/.ipfs/repo.lock: someone else has the lock
```

### trap-033-config

Arguments: `config Addresses.API 日本語`

status:

```diff
expected exit code 0, got exit code 1
```

stderr:

```diff
+ Error: lock /root/.ipfs/repo.lock: someone else has the lock
```

### trap-034-config

Arguments: `config Addresses.API ''`

status:

```diff
expected exit code 0, got exit code 1
```

stderr:

```diff
+ Error: lock /root/.ipfs/repo.lock: someone else has the lock
```

### trap-035-config

Arguments: `config Addresses.API 'é'`

status:

```diff
expected exit code 0, got exit code 1
```

stderr:

```diff
+ Error: lock /root/.ipfs/repo.lock: someone else has the lock
```

### trap-036-config

Arguments: `config Addresses.API İstanbul`

status:

```diff
expected exit code 0, got exit code 1
```

stderr:

```diff
+ Error: lock /root/.ipfs/repo.lock: someone else has the lock
```

### trap-037-config

Arguments: `config Addresses.API straße`

status:

```diff
expected exit code 0, got exit code 1
```

stderr:

```diff
+ Error: lock /root/.ipfs/repo.lock: someone else has the lock
```

### trap-038-config

Arguments: `config Addresses.API 'ılık ırmak'`

status:

```diff
expected exit code 0, got exit code 1
```

stderr:

```diff
+ Error: lock /root/.ipfs/repo.lock: someone else has the lock
```

### trap-039-config

Arguments: `config Addresses.API '👨‍👩‍👧 family'`

status:

```diff
expected exit code 0, got exit code 1
```

stderr:

```diff
+ Error: lock /root/.ipfs/repo.lock: someone else has the lock
```

### trap-040-config

Arguments: `config Addresses.API 'a b'`

status:

```diff
expected exit code 0, got exit code 1
```

stderr:

```diff
+ Error: lock /root/.ipfs/repo.lock: someone else has the lock
```

### trap-042-config

Arguments: `config '👍🏽 thumbs' /ip4/127.0.0.1/tcp/8181`

stderr:

```diff
- Error: failed to set config value: 👍🏽 thumbs not found (maybe use --json?)
+ Error: lock /root/.ipfs/repo.lock: someone else has the lock
```

### trap-043-config

Arguments: `config 日本語 /ip4/127.0.0.1/tcp/8181`

stderr:

```diff
- Error: failed to set config value: 日本語 not found (maybe use --json?)
+ Error: lock /root/.ipfs/repo.lock: someone else has the lock
```

### trap-044-config

Arguments: `config '' /ip4/127.0.0.1/tcp/8181`

stderr:

```diff
- Error: failed to set config value:  not found (maybe use --json?)
+ Error: lock /root/.ipfs/repo.lock: someone else has the lock
```

### trap-045-config

Arguments: `config 'é' /ip4/127.0.0.1/tcp/8181`

stderr:

```diff
- Error: failed to set config value: é not found (maybe use --json?)
+ Error: lock /root/.ipfs/repo.lock: someone else has the lock
```

### trap-046-config

Arguments: `config İstanbul /ip4/127.0.0.1/tcp/8181`

stderr:

```diff
- Error: failed to set config value: İstanbul not found (maybe use --json?)
+ Error: lock /root/.ipfs/repo.lock: someone else has the lock
```

### trap-047-config

Arguments: `config straße /ip4/127.0.0.1/tcp/8181`

stderr:

```diff
- Error: failed to set config value: straße not found (maybe use --json?)
+ Error: lock /root/.ipfs/repo.lock: someone else has the lock
```

### trap-048-config

Arguments: `config 'ılık ırmak' /ip4/127.0.0.1/tcp/8181`

stderr:

```diff
- Error: failed to set config value: ılık ırmak not found (maybe use --json?)
+ Error: lock /root/.ipfs/repo.lock: someone else has the lock
```

### trap-049-config

Arguments: `config '👨‍👩‍👧 family' /ip4/127.0.0.1/tcp/8181`

stderr:

```diff
- Error: failed to set config value: 👨‍👩‍👧 family not found (maybe use --json?)
+ Error: lock /root/.ipfs/repo.lock: someone else has the lock
```

### trap-050-config

Arguments: `config 'a b' /ip4/127.0.0.1/tcp/8181`

stderr:

```diff
- Error: failed to set config value: a b not found (maybe use --json?)
+ Error: lock /root/.ipfs/repo.lock: someone else has the lock
```

### trap-051-config

Arguments: `config Addresses.Gateway 'héllo wörld'`

status:

```diff
expected exit code 0, got exit code 1
```

stderr:

```diff
+ Error: lock /root/.ipfs/repo.lock: someone else has the lock
```

### trap-052-config

Arguments: `config Addresses.Gateway '👍🏽 thumbs'`

status:

```diff
expected exit code 0, got exit code 1
```

stderr:

```diff
+ Error: lock /root/.ipfs/repo.lock: someone else has the lock
```

### trap-053-config

Arguments: `config Addresses.Gateway 日本語`

status:

```diff
expected exit code 0, got exit code 1
```

stderr:

```diff
+ Error: lock /root/.ipfs/repo.lock: someone else has the lock
```

### trap-054-config

Arguments: `config Addresses.Gateway ''`

status:

```diff
expected exit code 0, got exit code 1
```

stderr:

```diff
+ Error: lock /root/.ipfs/repo.lock: someone else has the lock
```

### trap-055-config

Arguments: `config Addresses.Gateway 'é'`

status:

```diff
expected exit code 0, got exit code 1
```

stderr:

```diff
+ Error: lock /root/.ipfs/repo.lock: someone else has the lock
```

### trap-056-config

Arguments: `config Addresses.Gateway İstanbul`

status:

```diff
expected exit code 0, got exit code 1
```

stderr:

```diff
+ Error: lock /root/.ipfs/repo.lock: someone else has the lock
```

### trap-057-config

Arguments: `config Addresses.Gateway straße`

status:

```diff
expected exit code 0, got exit code 1
```

stderr:

```diff
+ Error: lock /root/.ipfs/repo.lock: someone else has the lock
```

### trap-058-config

Arguments: `config Addresses.Gateway 'ılık ırmak'`

status:

```diff
expected exit code 0, got exit code 1
```

stderr:

```diff
+ Error: lock /root/.ipfs/repo.lock: someone else has the lock
```

### trap-059-config

Arguments: `config Addresses.Gateway '👨‍👩‍👧 family'`

status:

```diff
expected exit code 0, got exit code 1
```

stderr:

```diff
+ Error: lock /root/.ipfs/repo.lock: someone else has the lock
```

### trap-060-config

Arguments: `config Addresses.Gateway 'a b'`

status:

```diff
expected exit code 0, got exit code 1
```

stderr:

```diff
+ Error: lock /root/.ipfs/repo.lock: someone else has the lock
```

### trap-061-config

Arguments: `config --json 'héllo wörld' false`

stderr:

```diff
- Error: failed to set config value: héllo wörld not found (maybe use --json?)
+ Error: lock /root/.ipfs/repo.lock: someone else has the lock
```

### trap-062-config

Arguments: `config --json '👍🏽 thumbs' false`

stderr:

```diff
- Error: failed to set config value: 👍🏽 thumbs not found (maybe use --json?)
+ Error: lock /root/.ipfs/repo.lock: someone else has the lock
```

### trap-063-config

Arguments: `config --json 日本語 false`

stderr:

```diff
- Error: failed to set config value: 日本語 not found (maybe use --json?)
+ Error: lock /root/.ipfs/repo.lock: someone else has the lock
```

### trap-064-config

Arguments: `config --json '' false`

stderr:

```diff
- Error: failed to set config value:  not found (maybe use --json?)
+ Error: lock /root/.ipfs/repo.lock: someone else has the lock
```

### trap-065-config

Arguments: `config --json 'é' false`

stderr:

```diff
- Error: failed to set config value: é not found (maybe use --json?)
+ Error: lock /root/.ipfs/repo.lock: someone else has the lock
```

### trap-066-config

Arguments: `config --json İstanbul false`

stderr:

```diff
- Error: failed to set config value: İstanbul not found (maybe use --json?)
+ Error: lock /root/.ipfs/repo.lock: someone else has the lock
```

### trap-067-config

Arguments: `config --json straße false`

stderr:

```diff
- Error: failed to set config value: straße not found (maybe use --json?)
+ Error: lock /root/.ipfs/repo.lock: someone else has the lock
```

### trap-068-config

Arguments: `config --json 'ılık ırmak' false`

stderr:

```diff
- Error: failed to set config value: ılık ırmak not found (maybe use --json?)
+ Error: lock /root/.ipfs/repo.lock: someone else has the lock
```

### trap-069-config

Arguments: `config --json '👨‍👩‍👧 family' false`

stderr:

```diff
- Error: failed to set config value: 👨‍👩‍👧 family not found (maybe use --json?)
+ Error: lock /root/.ipfs/repo.lock: someone else has the lock
```

### trap-070-config

Arguments: `config --json 'a b' false`

stderr:

```diff
- Error: failed to set config value: a b not found (maybe use --json?)
+ Error: lock /root/.ipfs/repo.lock: someone else has the lock
```

### trap-071-config

Arguments: `config --json Swarm.DisableNatPortMap 'héllo wörld'`

stderr:

```diff
- Error: failed to unmarshal json. invalid character 'h' looking for beginning of value
+ Error: lock /root/.ipfs/repo.lock: someone else has the lock
```

### trap-072-config

Arguments: `config --json Swarm.DisableNatPortMap '👍🏽 thumbs'`

stderr:

```diff
- Error: failed to unmarshal json. invalid character 'ð' looking for beginning of value
+ Error: lock /root/.ipfs/repo.lock: someone else has the lock
```

### trap-073-config

Arguments: `config --json Swarm.DisableNatPortMap 日本語`

stderr:

```diff
- Error: failed to unmarshal json. invalid character 'æ' looking for beginning of value
+ Error: lock /root/.ipfs/repo.lock: someone else has the lock
```

### trap-074-config

Arguments: `config --json Swarm.DisableNatPortMap ''`

stderr:

```diff
- Error: failed to unmarshal json. unexpected end of JSON input
+ Error: lock /root/.ipfs/repo.lock: someone else has the lock
```

### trap-075-config

Arguments: `config --json Swarm.DisableNatPortMap 'é'`

stderr:

```diff
- Error: failed to unmarshal json. invalid character 'e' looking for beginning of value
+ Error: lock /root/.ipfs/repo.lock: someone else has the lock
```

### trap-076-config

Arguments: `config --json Swarm.DisableNatPortMap İstanbul`

stderr:

```diff
- Error: failed to unmarshal json. invalid character 'Ä' looking for beginning of value
+ Error: lock /root/.ipfs/repo.lock: someone else has the lock
```

### trap-077-config

Arguments: `config --json Swarm.DisableNatPortMap straße`

stderr:

```diff
- Error: failed to unmarshal json. invalid character 's' looking for beginning of value
+ Error: lock /root/.ipfs/repo.lock: someone else has the lock
```

### trap-079-config

Arguments: `config --json Swarm.DisableNatPortMap '👨‍👩‍👧 family'`

stderr:

```diff
- Error: failed to unmarshal json. invalid character 'ð' looking for beginning of value
+ Error: lock /root/.ipfs/repo.lock: someone else has the lock
```

### trap-080-config

Arguments: `config --json Swarm.DisableNatPortMap 'a b'`

stderr:

```diff
- Error: failed to unmarshal json. invalid character 'a' looking for beginning of value
+ Error: lock /root/.ipfs/repo.lock: someone else has the lock
```

### trap-081-config

Arguments: `config 'héllo wörld' 5s`

stderr:

```diff
- Error: failed to set config value: héllo wörld not found (maybe use --json?)
+ Error: lock /root/.ipfs/repo.lock: someone else has the lock
```

### trap-082-config

Arguments: `config '👍🏽 thumbs' 5s`

stderr:

```diff
- Error: failed to set config value: 👍🏽 thumbs not found (maybe use --json?)
+ Error: lock /root/.ipfs/repo.lock: someone else has the lock
```

### trap-083-config

Arguments: `config 日本語 5s`

stderr:

```diff
- Error: failed to set config value: 日本語 not found (maybe use --json?)
+ Error: lock /root/.ipfs/repo.lock: someone else has the lock
```

### trap-084-config

Arguments: `config '' 5s`

stderr:

```diff
- Error: failed to set config value:  not found (maybe use --json?)
+ Error: lock /root/.ipfs/repo.lock: someone else has the lock
```

### trap-085-config

Arguments: `config 'é' 5s`

stderr:

```diff
- Error: failed to set config value: é not found (maybe use --json?)
+ Error: lock /root/.ipfs/repo.lock: someone else has the lock
```

### trap-086-config

Arguments: `config İstanbul 5s`

stderr:

```diff
- Error: failed to set config value: İstanbul not found (maybe use --json?)
+ Error: lock /root/.ipfs/repo.lock: someone else has the lock
```

### trap-087-config

Arguments: `config straße 5s`

stderr:

```diff
- Error: failed to set config value: straße not found (maybe use --json?)
+ Error: lock /root/.ipfs/repo.lock: someone else has the lock
```

### trap-088-config

Arguments: `config 'ılık ırmak' 5s`

stderr:

```diff
- Error: failed to set config value: ılık ırmak not found (maybe use --json?)
+ Error: lock /root/.ipfs/repo.lock: someone else has the lock
```

### trap-089-config

Arguments: `config '👨‍👩‍👧 family' 5s`

stderr:

```diff
- Error: failed to set config value: 👨‍👩‍👧 family not found (maybe use --json?)
+ Error: lock /root/.ipfs/repo.lock: someone else has the lock
```

### trap-090-config

Arguments: `config 'a b' 5s`

stderr:

```diff
- Error: failed to set config value: a b not found (maybe use --json?)
+ Error: lock /root/.ipfs/repo.lock: someone else has the lock
```

### trap-091-config

Arguments: `config AutoTLS.RegistrationDelay 'héllo wörld'`

stderr:

```diff
- Error: failed to set config value: failure to decode config: time: invalid duration "h\xc3\xa9llo w\xc3\xb6rld" (maybe use --json?)
+ Error: lock /root/.ipfs/repo.lock: someone else has the lock
```

### trap-092-config

Arguments: `config AutoTLS.RegistrationDelay '👍🏽 thumbs'`

stderr:

```diff
- Error: failed to set config value: failure to decode config: time: invalid duration "\xf0\x9f\x91\x8d\xf0\x9f\x8f\xbd thumbs" (maybe use --json?)
+ Error: lock /root/.ipfs/repo.lock: someone else has the lock
```

### trap-093-config

Arguments: `config AutoTLS.RegistrationDelay 日本語`

stderr:

```diff
- Error: failed to set config value: failure to decode config: time: invalid duration "\xe6\x97\xa5\xe6\x9c\xac\xe8\xaa\x9e" (maybe use --json?)
+ Error: lock /root/.ipfs/repo.lock: someone else has the lock
```

### trap-094-config

Arguments: `config AutoTLS.RegistrationDelay ''`

status:

```diff
expected exit code 0, got exit code 1
```

stderr:

```diff
+ Error: lock /root/.ipfs/repo.lock: someone else has the lock
```

### trap-095-config

Arguments: `config AutoTLS.RegistrationDelay 'é'`

stderr:

```diff
- Error: failed to set config value: failure to decode config: time: invalid duration "e\xcc\x81" (maybe use --json?)
+ Error: lock /root/.ipfs/repo.lock: someone else has the lock
```

### trap-096-config

Arguments: `config AutoTLS.RegistrationDelay İstanbul`

stderr:

```diff
- Error: failed to set config value: failure to decode config: time: invalid duration "\xc4\xb0stanbul" (maybe use --json?)
+ Error: lock /root/.ipfs/repo.lock: someone else has the lock
```

### trap-097-config

Arguments: `config AutoTLS.RegistrationDelay straße`

stderr:

```diff
- Error: failed to set config value: failure to decode config: time: invalid duration "stra\xc3\x9fe" (maybe use --json?)
+ Error: lock /root/.ipfs/repo.lock: someone else has the lock
```

### trap-098-config

Arguments: `config AutoTLS.RegistrationDelay 'ılık ırmak'`

stderr:

```diff
- Error: failed to set config value: failure to decode config: time: invalid duration "\xc4\xb1l\xc4\xb1k \xc4\xb1rmak" (maybe use --json?)
+ Error: lock /root/.ipfs/repo.lock: someone else has the lock
```

### trap-099-config

Arguments: `config AutoTLS.RegistrationDelay '👨‍👩‍👧 family'`

stderr:

```diff
- Error: failed to set config value: failure to decode config: time: invalid duration "\xf0\x9f\x91\xa8\xe2\x80\x8d\xf0\x9f\x91\xa9\xe2\x80\x8d\xf0\x9f\x91\xa7 family" (maybe use --json?)
+ Error: lock /root/.ipfs/repo.lock: someone else has the lock
```

### trap-100-config

Arguments: `config AutoTLS.RegistrationDelay 'a b'`

stderr:

```diff
- Error: failed to set config value: failure to decode config: time: invalid duration "a\xc2\xa0b" (maybe use --json?)
+ Error: lock /root/.ipfs/repo.lock: someone else has the lock
```

### trap-101-add

Arguments: `add -q --cid-version -7`

status:

```diff
expected exit code 0, got exit code 1
```

stdout:

```diff
- QmYDAmHsFu5oWsJU21esKnN4ZRyE8txJNvrZxvxXLymC2L
```

stderr:

```diff
+ Error: lock /root/.ipfs/repo.lock: someone else has the lock
```

### trap-102-add

Arguments: `add -q --cid-version 0`

status:

```diff
expected exit code 0, got exit code 1
```

stdout:

```diff
- QmYDAmHsFu5oWsJU21esKnN4ZRyE8txJNvrZxvxXLymC2L
```

stderr:

```diff
+ Error: lock /root/.ipfs/repo.lock: someone else has the lock
```

### trap-103-add

Arguments: `add -q --cid-version -1`

status:

```diff
expected exit code 0, got exit code 1
```

stdout:

```diff
- QmYDAmHsFu5oWsJU21esKnN4ZRyE8txJNvrZxvxXLymC2L
```

stderr:

```diff
+ Error: lock /root/.ipfs/repo.lock: someone else has the lock
```

### trap-110-add

Arguments: `add -q --cid-version 1`

status:

```diff
expected exit code 0, got exit code 1
```

stdout:

```diff
- bafkreihdwdcefgh4dqkjv67uzcmw7ojee6xedzdetojuzjevtenxquvyku
```

stderr:

```diff
+ Error: lock /root/.ipfs/repo.lock: someone else has the lock
```

### trap-111-add

Arguments: `add -q --cid-version 1`

status:

```diff
expected exit code 0, got exit code 1
```

stdout:

```diff
- bafkreigedikf7z25v2yl4kqkfl47qdqf4l366dv4hez2hcdzvcmr76jeku
```

stderr:

```diff
+ Error: lock /root/.ipfs/repo.lock: someone else has the lock
```

### trap-112-add

Arguments: `add -q --cid-version 1`

status:

```diff
expected exit code 0, got exit code 1
```

stdout:

```diff
- bafkreifmdkfysey6axh7w5ewv7nko5z6ntgkgjlvhxui6wljubrvo4b4he
```

stderr:

```diff
+ Error: lock /root/.ipfs/repo.lock: someone else has the lock
```

### trap-113-cat

Arguments: `cat 'héllo wörld'`

stderr:

```diff
- Error: invalid path "héllo wörld": path does not have enough components
+ Error: lock /root/.ipfs/repo.lock: someone else has the lock
```

### trap-114-cat

Arguments: `cat '👍🏽 thumbs'`

stderr:

```diff
- Error: invalid path "👍🏽 thumbs": path does not have enough components
+ Error: lock /root/.ipfs/repo.lock: someone else has the lock
```

### trap-115-cat

Arguments: `cat 日本語`

stderr:

```diff
- Error: invalid path "日本語": path does not have enough components
+ Error: lock /root/.ipfs/repo.lock: someone else has the lock
```

### trap-116-cat

Arguments: `cat ''`

stderr:

```diff
- Error: invalid path "": path does not have enough components
+ Error: lock /root/.ipfs/repo.lock: someone else has the lock
```

### trap-117-cat

Arguments: `cat 'é'`

stderr:

```diff
- Error: invalid path "é": path does not have enough components
+ Error: lock /root/.ipfs/repo.lock: someone else has the lock
```

### trap-118-cat

Arguments: `cat İstanbul`

stderr:

```diff
- Error: invalid path "İstanbul": path does not have enough components
+ Error: lock /root/.ipfs/repo.lock: someone else has the lock
```

### trap-119-cat

Arguments: `cat straße`

stderr:

```diff
- Error: invalid path "straße": path does not have enough components
+ Error: lock /root/.ipfs/repo.lock: someone else has the lock
```

### trap-120-cat

Arguments: `cat 'ılık ırmak'`

stderr:

```diff
- Error: invalid path "ılık ırmak": path does not have enough components
+ Error: lock /root/.ipfs/repo.lock: someone else has the lock
```

### trap-121-cat

Arguments: `cat '👨‍👩‍👧 family'`

stderr:

```diff
- Error: invalid path "👨\u200d👩\u200d👧 family": path does not have enough components
+ Error: lock /root/.ipfs/repo.lock: someone else has the lock
```

### trap-122-cat

Arguments: `cat 'a b'`

stderr:

```diff
- Error: invalid path "a\u00a0b": path does not have enough components
+ Error: lock /root/.ipfs/repo.lock: someone else has the lock
```

### trap-143-dag

Arguments: `dag get 'héllo wörld'`

stderr:

```diff
- Error: invalid path "héllo wörld": path does not have enough components
+ Error: lock /root/.ipfs/repo.lock: someone else has the lock
```

### trap-144-dag

Arguments: `dag get '👍🏽 thumbs'`

stderr:

```diff
- Error: invalid path "👍🏽 thumbs": path does not have enough components
+ Error: lock /root/.ipfs/repo.lock: someone else has the lock
```

### trap-145-dag

Arguments: `dag get 日本語`

stderr:

```diff
- Error: invalid path "日本語": path does not have enough components
+ Error: lock /root/.ipfs/repo.lock: someone else has the lock
```

### trap-146-dag

Arguments: `dag get ''`

stderr:

```diff
- Error: invalid path "": path does not have enough components
+ Error: lock /root/.ipfs/repo.lock: someone else has the lock
```

### trap-147-dag

Arguments: `dag get 'é'`

stderr:

```diff
- Error: invalid path "é": path does not have enough components
+ Error: lock /root/.ipfs/repo.lock: someone else has the lock
```

### trap-148-dag

Arguments: `dag get İstanbul`

stderr:

```diff
- Error: invalid path "İstanbul": path does not have enough components
+ Error: lock /root/.ipfs/repo.lock: someone else has the lock
```

### trap-149-dag

Arguments: `dag get straße`

stderr:

```diff
- Error: invalid path "straße": path does not have enough components
+ Error: lock /root/.ipfs/repo.lock: someone else has the lock
```

### trap-150-dag

Arguments: `dag get 'ılık ırmak'`

stderr:

```diff
- Error: invalid path "ılık ırmak": path does not have enough components
+ Error: lock /root/.ipfs/repo.lock: someone else has the lock
```

### trap-151-dag

Arguments: `dag get '👨‍👩‍👧 family'`

stderr:

```diff
- Error: invalid path "👨\u200d👩\u200d👧 family": path does not have enough components
+ Error: lock /root/.ipfs/repo.lock: someone else has the lock
```

### trap-152-dag

Arguments: `dag get 'a b'`

stderr:

```diff
- Error: invalid path "a\u00a0b": path does not have enough components
+ Error: lock /root/.ipfs/repo.lock: someone else has the lock
```

### trap-173-files

Arguments: `files cp 'héllo wörld' /docs/hello.txt`

stderr:

```diff
- Error: paths must start with a leading slash
+ Error: lock /root/.ipfs/repo.lock: someone else has the lock
```

### trap-174-files

Arguments: `files cp '👍🏽 thumbs' /docs/hello.txt`

stderr:

```diff
- Error: paths must start with a leading slash
+ Error: lock /root/.ipfs/repo.lock: someone else has the lock
```

### trap-175-files

Arguments: `files cp 日本語 /docs/hello.txt`

stderr:

```diff
- Error: paths must start with a leading slash
+ Error: lock /root/.ipfs/repo.lock: someone else has the lock
```

### trap-176-files

Arguments: `files cp '' /docs/hello.txt`

stderr:

```diff
- Error: paths must not be empty
+ Error: lock /root/.ipfs/repo.lock: someone else has the lock
```

### trap-177-files

Arguments: `files cp 'é' /docs/hello.txt`

stderr:

```diff
- Error: paths must start with a leading slash
+ Error: lock /root/.ipfs/repo.lock: someone else has the lock
```

### trap-178-files

Arguments: `files cp İstanbul /docs/hello.txt`

stderr:

```diff
- Error: paths must start with a leading slash
+ Error: lock /root/.ipfs/repo.lock: someone else has the lock
```

### trap-179-files

Arguments: `files cp straße /docs/hello.txt`

stderr:

```diff
- Error: paths must start with a leading slash
+ Error: lock /root/.ipfs/repo.lock: someone else has the lock
```

### trap-180-files

Arguments: `files cp 'ılık ırmak' /docs/hello.txt`

stderr:

```diff
- Error: paths must start with a leading slash
+ Error: lock /root/.ipfs/repo.lock: someone else has the lock
```

### trap-181-files

Arguments: `files cp '👨‍👩‍👧 family' /docs/hello.txt`

stderr:

```diff
- Error: paths must start with a leading slash
+ Error: lock /root/.ipfs/repo.lock: someone else has the lock
```

### trap-182-files

Arguments: `files cp 'a b' /docs/hello.txt`

stderr:

```diff
- Error: paths must start with a leading slash
+ Error: lock /root/.ipfs/repo.lock: someone else has the lock
```

### trap-183-files

Arguments: `files cp /ipfs/QmWATWQ7fVPP2EFGu71UkfnqhYXDYH566qy47CnJDgvs8u 'héllo wörld'`

stderr:

```diff
- Error: paths must start with a leading slash
+ Error: lock /root/.ipfs/repo.lock: someone else has the lock
```

### trap-184-files

Arguments: `files cp /ipfs/QmWATWQ7fVPP2EFGu71UkfnqhYXDYH566qy47CnJDgvs8u '👍🏽 thumbs'`

stderr:

```diff
- Error: paths must start with a leading slash
+ Error: lock /root/.ipfs/repo.lock: someone else has the lock
```

### trap-185-files

Arguments: `files cp /ipfs/QmWATWQ7fVPP2EFGu71UkfnqhYXDYH566qy47CnJDgvs8u 日本語`

stderr:

```diff
- Error: paths must start with a leading slash
+ Error: lock /root/.ipfs/repo.lock: someone else has the lock
```

### trap-186-files

Arguments: `files cp /ipfs/QmWATWQ7fVPP2EFGu71UkfnqhYXDYH566qy47CnJDgvs8u ''`

stderr:

```diff
- Error: paths must not be empty
+ Error: lock /root/.ipfs/repo.lock: someone else has the lock
```

### trap-187-files

Arguments: `files cp /ipfs/QmWATWQ7fVPP2EFGu71UkfnqhYXDYH566qy47CnJDgvs8u 'é'`

stderr:

```diff
- Error: paths must start with a leading slash
+ Error: lock /root/.ipfs/repo.lock: someone else has the lock
```

### trap-188-files

Arguments: `files cp /ipfs/QmWATWQ7fVPP2EFGu71UkfnqhYXDYH566qy47CnJDgvs8u İstanbul`

stderr:

```diff
- Error: paths must start with a leading slash
+ Error: lock /root/.ipfs/repo.lock: someone else has the lock
```

### trap-189-files

Arguments: `files cp /ipfs/QmWATWQ7fVPP2EFGu71UkfnqhYXDYH566qy47CnJDgvs8u straße`

stderr:

```diff
- Error: paths must start with a leading slash
+ Error: lock /root/.ipfs/repo.lock: someone else has the lock
```

### trap-190-files

Arguments: `files cp /ipfs/QmWATWQ7fVPP2EFGu71UkfnqhYXDYH566qy47CnJDgvs8u 'ılık ırmak'`

stderr:

```diff
- Error: paths must start with a leading slash
+ Error: lock /root/.ipfs/repo.lock: someone else has the lock
```

### trap-191-files

Arguments: `files cp /ipfs/QmWATWQ7fVPP2EFGu71UkfnqhYXDYH566qy47CnJDgvs8u '👨‍👩‍👧 family'`

stderr:

```diff
- Error: paths must start with a leading slash
+ Error: lock /root/.ipfs/repo.lock: someone else has the lock
```

### trap-192-files

Arguments: `files cp /ipfs/QmWATWQ7fVPP2EFGu71UkfnqhYXDYH566qy47CnJDgvs8u 'a b'`

stderr:

```diff
- Error: paths must start with a leading slash
+ Error: lock /root/.ipfs/repo.lock: someone else has the lock
```

### trap-244-resolve

Arguments: `resolve -r '👍🏽 thumbs'`

stderr:

```diff
- Error: invalid path "👍🏽 thumbs": path does not have enough components
+ Error: lock /root/.ipfs/repo.lock: someone else has the lock
```

### trap-245-resolve

Arguments: `resolve -r 日本語`

stderr:

```diff
- Error: invalid path "日本語": path does not have enough components
+ Error: lock /root/.ipfs/repo.lock: someone else has the lock
```

### trap-246-resolve

Arguments: `resolve -r ''`

stderr:

```diff
- Error: invalid path "": path does not have enough components
+ Error: lock /root/.ipfs/repo.lock: someone else has the lock
```

### trap-247-resolve

Arguments: `resolve -r 'é'`

stderr:

```diff
- Error: invalid path "é": path does not have enough components
+ Error: lock /root/.ipfs/repo.lock: someone else has the lock
```

### trap-248-resolve

Arguments: `resolve -r İstanbul`

stderr:

```diff
- Error: invalid path "İstanbul": path does not have enough components
+ Error: lock /root/.ipfs/repo.lock: someone else has the lock
```

### trap-249-resolve

Arguments: `resolve -r straße`

stderr:

```diff
- Error: invalid path "straße": path does not have enough components
+ Error: lock /root/.ipfs/repo.lock: someone else has the lock
```

### trap-250-resolve

Arguments: `resolve -r 'ılık ırmak'`

stderr:

```diff
- Error: invalid path "ılık ırmak": path does not have enough components
+ Error: lock /root/.ipfs/repo.lock: someone else has the lock
```

### trap-251-resolve

Arguments: `resolve -r '👨‍👩‍👧 family'`

stderr:

```diff
- Error: invalid path "👨\u200d👩\u200d👧 family": path does not have enough components
+ Error: lock /root/.ipfs/repo.lock: someone else has the lock
```

### trap-252-resolve

Arguments: `resolve -r 'a b'`

stderr:

```diff
- Error: invalid path "a\u00a0b": path does not have enough components
+ Error: lock /root/.ipfs/repo.lock: someone else has the lock
```
