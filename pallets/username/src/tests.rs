use crate::mock::*;
use frame_support::{assert_ok, BoundedVec};
use sp_core::H160;

#[test]
fn insert_username_works() {
    new_test_ext().execute_with(|| {
        // Go past genesis block so events get deposited
        System::set_block_number(1);

        let eth_address = H160::repeat_byte(0x12);
        let username: BoundedVec<_, _> = b"alice".to_vec().try_into().unwrap();

        assert_ok!(Username::insert_username(
            RuntimeOrigin::signed(1),
            eth_address,
            username.clone()
        ));

        let stored = Username::username_map(eth_address).unwrap();
        assert_eq!(stored, username)
    });
}
