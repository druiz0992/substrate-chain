use jsonrpsee::RpcModule;
use pallet_username::runtime_api::UsernameApi;
use sp_api::ProvideRuntimeApi;
use sp_blockchain::HeaderBackend;
use sp_core::H160;
use std::sync::Arc;

use jsonrpsee::core::RpcResult;
use jsonrpsee::types::ErrorObject;
use sp_runtime::generic::{Block as GenericBlock, Header};
use sp_runtime::traits::BlakeTwo256;
use sp_runtime::OpaqueExtrinsic;

/// The Block type used in RPC and runtime API
pub type Block = GenericBlock<Header<u32, BlakeTwo256>, OpaqueExtrinsic>;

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
