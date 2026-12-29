#![cfg(feature = "serde")]

use math::{random::Seed, vector::Vector3};
use serde::{de::DeserializeOwned, Serialize};

#[test]
fn vector3_and_seed_support_serde() {
    fn assert_serde<T: Serialize + DeserializeOwned>() {}

    assert_serde::<Vector3>();
    assert_serde::<Seed>();
}
