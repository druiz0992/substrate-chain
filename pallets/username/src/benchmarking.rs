//! Benchmarking setup for pallet-username

use super::*;

#[allow(unused)]
use crate::Pallet as Username;
use frame_benchmarking::v2::*;
use frame_system::RawOrigin;

#[benchmarks]
mod benchmarks {
    use super::*;

    #[benchmark]
    fn insert_username() {
        let value = 100u32;
        let caller: T::AccountId = whitelisted_caller();
        #[extrinsic_call]
        do_something(RawOrigin::Signed(caller), value);

        assert_eq!(Something::<T>::get(), Some(value));
    }

    impl_benchmark_test_suite!(Username, crate::mock::new_test_ext(), crate::mock::Test);
}
