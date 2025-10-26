#![cfg_attr(not(feature = "std"), no_std)]

pub use pallet::*;

#[cfg(test)]
mod mock;

#[cfg(test)]
mod tests;

pub mod runtime_api;
pub use runtime_api::*;

#[cfg(feature = "runtime-benchmarks")]
mod benchmarking;
pub mod weights;
pub use weights::*;

#[frame_support::pallet]
pub mod pallet {
    use super::*;
    use frame_support::{pallet_prelude::*, traits::ConstU32, Blake2_128Concat, BoundedVec};
    use frame_system::pallet_prelude::*;
    use sp_core::H160;

    #[pallet::pallet]
    pub struct Pallet<T>(_);

    #[pallet::config]
    pub trait Config: frame_system::Config {
        /// The overarching runtime event type.
        type WeightInfo: WeightInfo;
    }

    pub type MaxUserNameLen = ConstU32<32>;

    /// A storage item for this pallet.
    ///
    ///  We are declaring a storage item called `UsernameMap` that stores a BoundedVec<u8, N> representing
    ///  an N byte string (ie, username) using as key the AccountId.
    #[pallet::storage]
    #[pallet::getter(fn username_map)]
    pub type UsernameMap<T> =
        StorageMap<_, Blake2_128Concat, H160, BoundedVec<u8, MaxUserNameLen>, OptionQuery>;

    #[pallet::call]
    impl<T: Config> Pallet<T> {
        /// Store/update a username using Ethereum address as Key.
        ///
        /// It checks that the _origin_ for this call is _Signed_ and returns a dispatch
        /// error if it isn't.
        #[pallet::call_index(0)]
        #[pallet::weight(T::WeightInfo::insert_username())]
        pub fn insert_username(
            origin: OriginFor<T>,
            eth_address: H160,
            username: BoundedVec<u8, MaxUserNameLen>,
        ) -> DispatchResult {
            let _who = ensure_signed(origin)?;

            UsernameMap::<T>::insert(eth_address, username);

            Ok(())
        }
    }
}
