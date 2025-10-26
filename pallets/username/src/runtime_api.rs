use sp_api::decl_runtime_apis;
use sp_core::H160;
use sp_runtime::Vec;

decl_runtime_apis! {
    pub trait UsernameApi {
        /// Returns the username associated with the Ethereum address
        fn get_username(eth_address: H160) -> Option<Vec<u8>>;
    }
}
