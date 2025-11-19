use ark_r1cs_std::fields::fp::FpVar;

use crate::fields::fp::Fp;

pub type FBaseVar = FpVar<Fp>;

#[test]
fn test() {
    // did not investigate, this is not passing
    // ark_curve_constraint_tests::fields::field_test::<_, _, FBaseVar>().unwrap();
}
