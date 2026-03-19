use super::*;

fn check(op: AugAssignOp) {
    let c = op.clone();
    assert_eq!(op, c);
    let _ = format!("{op:?}");
}

#[test] fn test_aug_add()     { check(AugAssignOp::Add); }
#[test] fn test_aug_sub()     { check(AugAssignOp::Sub); }
#[test] fn test_aug_mul()     { check(AugAssignOp::Mul); }
#[test] fn test_aug_div()     { check(AugAssignOp::Div); }
#[test] fn test_aug_mod()     { check(AugAssignOp::Mod); }
#[test] fn test_aug_bit_and() { check(AugAssignOp::BitAnd); }
#[test] fn test_aug_bit_or()  { check(AugAssignOp::BitOr); }
#[test] fn test_aug_bit_xor() { check(AugAssignOp::BitXor); }
#[test] fn test_aug_shl()     { check(AugAssignOp::Shl); }
#[test] fn test_aug_shr()     { check(AugAssignOp::Shr); }

#[test]
fn test_aug_assign_op_distinct() {
    assert_ne!(AugAssignOp::Add, AugAssignOp::Sub);
    assert_ne!(AugAssignOp::Shl, AugAssignOp::Shr);
    assert_ne!(AugAssignOp::BitAnd, AugAssignOp::BitOr);
    assert_ne!(AugAssignOp::Div, AugAssignOp::Mod);
}
