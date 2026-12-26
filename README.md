# Nitro Shield

An independent security SDK project for native apps, React Native and managed web deployments. Vendor integrations are planned. No production provider is shipping yet.

## Engineering resources

1. Start with the [reuse review](docs/Nitro-Shield-Reuse-Review.md) for package selection, coverage limits and outstanding evidence.
2. Follow the [official SDK integration plan](docs/Nitro-Shield-Official-SDK-Plan.md) for the Expo 59 fork, Nitro v1 boundaries, QNX image responsibilities and acceptance tests.
3. Filter the [repository inventory](docs/Nitro-Shield-Repository-Inventory.csv) by review depth. The 608 repository listings and 161 build entries overlap. A listed dependency is not an endorsement.
4. Consult the [vendor reference map](docs/vendor-map.md) before introducing a dependency.

Keep application frameworks and OS dependencies out of shared Rust contracts. QNX and BlackBerry Dynamics are separate providers. Marathon is one consumer. Confirm licensing and actual device behavior before claiming protection.
