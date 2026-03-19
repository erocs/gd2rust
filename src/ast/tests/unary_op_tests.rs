use super::*;

#[test] fn test_unary_neg()     { let op = UnaryOp::Neg;    assert_eq!(op.clone(), op); let _ = format!("{op:?}"); }
#[test] fn test_unary_not()     { let op = UnaryOp::Not;    assert_eq!(op.clone(), op); let _ = format!("{op:?}"); }
#[test] fn test_unary_bit_not() { let op = UnaryOp::BitNot; assert_eq!(op.clone(), op); let _ = format!("{op:?}"); }

#[test]
fn test_unary_op_all_distinct() {
    assert_ne!(UnaryOp::Neg, UnaryOp::Not);
    assert_ne!(UnaryOp::Not, UnaryOp::BitNot);
    assert_ne!(UnaryOp::Neg, UnaryOp::BitNot);
}
