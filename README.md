# pallet-username

A simple Substrate pallet that allows storing and retrieving **usernames** associated with **Ethereum (H160) addresses**.

It provides:
- A signed extrinsic for inserting or updating a username.
- Safe bounded storage (`BoundedVec<u8, ConstU32<32>>`) to prevent oversized values.
- Read access to usernames through RPC queries.


##  Storage

| Name | Type | Description |
|------|------|--------------|
| `UsernameMap` | `StorageMap<H160, BoundedVec<u8, MaxUserNameLen>>` | Maps an Ethereum address (`H160`) to a bounded username (max 32 bytes). |

Example:
```rust
UsernameMap::<T>::insert(H160::repeat_byte(0x11), b"alice".to_vec().try_into().unwrap());
```

## Improvements
- Ensure username length is less than MaxUserNameLen (32 bytes).
- Ensure that user has private key associated to Ethereum address before inserting username
- Add reverse lookup (username -> address)
- Send event when new username is registered

## Dependencies

Make sure you ahve Rust installed and nightly toolchain set up:

```bash
curl --proto '=https' --tlsv1.2 -sSf https://sh.rustup.rs | sh
rustup default stable
rustup update
rustup target add wasm32-unknown-unknown --toolchain stable
```

Install Substrate dependencies (Ubuntu).
```bash
sudo apt update
sudo apt install -y git clang libssl-dev llvm libudev-dev pkg-config build-essential cmake
```

## Building Project 
```
cargo build --release 
```

## Launching a Two-Node Network

This guide explains how to run a **two-node local test network** using the **Solochain Template**.  
We’ll start **Node 1** and **Node 2**, connect them together, and verify synchronization.

---

###  Prerequisites

Make sure you have:
- Rust toolchain with Substrate dependencies installed
- The node built:
  ```bash
  cargo build --release
  ```


### Start Node 1

``` 
  ./target/release/solochain-template-node \
  --base-path ./node_1 \
  --chain local \
  --alice \
  --validator

```


Node 1 will start. Look for `local node identity` and copy key (for example `12D3KooWPQ56pME9JCdAh16HmR5wxYFp2ukmsPUbVJB89W21Rbam`)
Node 1 is accessible in port `9944`.

### Initialize Node's 2 Key

```bash
 ./target/release/solochain-template-node \
  --base-path ./node_2 \
  --dev
```

This creates  key at ./node_2/chains/dev/network/secret_ed25519. Copy key into local testnet folder

```bash
mkdir -p ./node_2/chains/local_testnet/network
cp ./node_2/chains/dev/network/secret_ed25519 ./node_2/chains/local_testnet/network/
```

### Start Node 2

```bash
./target/release/solochain-template-node \
  --base-path ./node_2 \
  --chain local \
  --bob \
  --port 30334 \
  --rpc-port 9934 \
  --validator \
  --bootnodes /ip4/127.0.0.1/tcp/30333/p2p/<ALICE_PEER_ID>
```

Replace <ALICE_PEER_ID> with the ID you copied from Alice’s logs.

Node 2 is accessible in port `9934`.

### Store Username

Storage is done via [Polkadot App](https://polkadot.js.org/apps)
1. In Polkadot.js App, click the top-left network dropdown → “Development” → “Custom Endpoint”.  
Enter `ws://127.0.0.1:9944` for Node 1, or `ws://127.0.0.1:9934` for Node 2.
2. Select username pallet.
3. Select insert_username,
4. Choose your account (e.g. ALICE).
5. Enter parameters:
Ethereum address (e.g., 0x1234567890abcdef1234567890abcdef12345678)
Username: (e.g., "alice")
6. Click Submit Transaction.
7. Wait until transaction is validated

### Retreive Username via RPC

1. Retrieve name via Node1
```bash
curl -H "Content-Type: application/json"   -d '{
        "jsonrpc":"2.0",
        "id":1,
        "method":"username_getUsername",
        "params":["0x1234567890abcdef1234567890abcdef12345678"]
      }'   http://127.0.0.1:9944
```

2. Retrieve name via Node2

```bash
curl -H "Content-Type: application/json"   -d '{
        "jsonrpc":"2.0",
        "id":1,
        "method":"username_getUsername",
        "params":["0x1234567890abcdef1234567890abcdef12345678"]
      }'   http://127.0.0.1:9934
```

`alice` should be returned from both nodes.

**NOTE** Ethereum address can go with or without `0x`.



## Test

```
cargo test -p pallet-username
```

## Description

Storage is done in `pallets/username/src/lib.rs` using a StorageMap Key/Value persistent collection stored onchain and accessible via runtime calls. Key is a 20 byte Ethereum address, and value is a 32 byte username.

**NOTE** Currently, no check is done if username goes beyond this length. The runtime will panic if username exceeds length.

```rust
 pub type MaxUserNameLen = ConstU32<32>;

 pub fn insert_username(
            origin: OriginFor<T>,
            eth_address: H160,
            username: BoundedVec<u8, MaxUserNameLen>,
        ) -> DispatchResult {
            let _who = ensure_signed(origin)?;

            UsernameMap::<T>::insert(eth_address, username);

            Ok(())
        }
```

One basic test has been added to `tests` folder.

In `pallets/username/src/runtime_api.rs`, the `username` runtime API is declared. This API will enable to access the contents of the StorageMap via a RPC method.

```rust
decl_runtime_apis! {
    pub trait UsernameApi {
        /// Returns the username associated with the Ethereum address
        fn get_username(eth_address: H160) -> Option<Vec<u8>>;
    }
}
```

The runtime is defined and compiled in `runtime/src/lib.rs`. To include `username` pallet in the runtime, it needs to be registered

```rust
#[runtime::pallet_index(7)]
pub type Username = pallet_username;
```

The implementation of the `username` runtime API is provided in `runtime/src/apis.rs`.

```rust
    impl pallet_username::runtime_api::UsernameApi<Block> for Runtime {
        fn get_username(
            eth_address: sp_core::H160,
        ) -> Option<Vec<u8>> {
                pallet_username::UsernameMap::<Runtime>::get(eth_address).map(|bv| bv.to_vec())

        }
    }
```

Last part is the definition of the node layer, an executable that runs the blockchain. One of the services provided by the node is to bridge between external requests via RPC and the runtime. So, in this crate you can find the definition of the RPC method to retrieve the username.

There are two parts:
1. `node/src/rpc/mod.rs`  is where all RPC endpoints are instantiated.
 
```rust
 let username_rpc = create_username_rpc(client.clone());
 module.merge(username_rpc).unwrap();
 ```

 2. `node/src/rpc/username.rs` is the actual implementation. It parses the parameters of the RPC request, calls the `get_username()`runtime API, and returns the result as JSON.

```rust

/// Creates a simple RPC module exposing `username_getUsername`.
pub fn create_username_rpc<C>(client: Arc<C>) -> RpcModule<()>
where
    C: ProvideRuntimeApi<Block> + HeaderBackend<Block> + 'static,
    C::Api: UsernameApi<Block>,
{
    let mut module = RpcModule::new(());

    module
        .register_method(
            "username_getUsername",
            move |params, _ctx, _id| -> RpcResult<Option<String>> {
                let params: Vec<String> = params.parse()?;
                let eth_address = params
                    .get(0)
                    .ok_or_else(|| {
                        ErrorObject::owned(1, "Missing Ethereum address param", None::<()>)
                    })?
                    .trim_start_matches("0x")
                    .parse::<H160>()
                    .map_err(|_| ErrorObject::owned(1, "Invalid Ethereum address", None::<()>))?;

                let best_hash = client.info().best_hash;

                let api = client.runtime_api();
                let username = api.get_username(best_hash, eth_address).map_err(|e| {
                    ErrorObject::owned(1, format!("Runtime API error: {:?}", e), None::<()>)
                })?;
                let username = username.map(|b| String::from_utf8_lossy(&b).into_owned());

                Ok(username)
            },
        )
        .unwrap();

    module
}
```
