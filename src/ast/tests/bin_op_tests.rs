use super::*;

fn check(op: BinOp) {
    let c = op.clone();
    assert_eq!(op, c);
    let _ = format!("{op:?}");
}

#[test] fn test_bin_op_add()     { check(BinOp::Add); }
#[test] fn test_bin_op_sub()     { check(BinOp::Sub); }
#[test] fn test_bin_op_mul()     { check(BinOp::Mul); }
#[test] fn test_bin_op_div()     { check(BinOp::Div); }
#[test] fn test_bin_op_mod()     { check(BinOp::Mod); }
#[test] fn test_bin_op_pow()     { check(BinOp::Pow); }
#[test] fn test_bin_op_eq()      { check(BinOp::Eq); }
#[test] fn test_bin_op_ne()      { check(BinOp::Ne); }
#[test] fn test_bin_op_lt()      { check(BinOp::Lt); }
#[test] fn test_bin_op_gt()      { check(BinOp::Gt); }
#[test] fn test_bin_op_le()      { check(BinOp::Le); }
#[test] fn test_bin_op_ge()      { check(BinOp::Ge); }
#[test] fn test_bin_op_and()     { check(BinOp::And); }
#[test] fn test_bin_op_or()      { check(BinOp::Or); }
#[test] fn test_bin_op_bit_and() { check(BinOp::BitAnd); }
#[test] fn test_bin_op_bit_or()  { check(BinOp::BitOr); }
#[test] fn test_bin_op_bit_xor() { check(BinOp::BitXor); }
#[test] fn test_bin_op_shl()     { check(BinOp::Shl); }
#[test] fn test_bin_op_shr()     { check(BinOp::Shr); }
#[test] fn test_bin_op_is()      { check(BinOp::Is); }
#[test] fn test_bin_op_is_not()  { check(BinOp::IsNot); }
#[test] fn test_bin_op_in()      { check(BinOp::In); }
#[test] fn test_bin_op_not_in()  { check(BinOp::NotIn); }
#[test] fn test_bin_op_as()      { check(BinOp::As); }

#[test]
fn test_bin_op_distinct_variants() {
    assert_ne!(BinOp::Add, BinOp::Sub);
    assert_ne!(BinOp::And, BinOp::Or);
    assert_ne!(BinOp::Is, BinOp::IsNot);
    assert_ne!(BinOp::In, BinOp::NotIn);
    assert_ne!(BinOp::Eq, BinOp::Ne);
    assert_ne!(BinOp::Lt, BinOp::Gt);
}
