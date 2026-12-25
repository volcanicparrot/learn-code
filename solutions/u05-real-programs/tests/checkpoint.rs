use u05_real_programs::*;

#[test]
fn sums() {
    assert_eq!(thread_sum(100), 5050);
    assert_eq!(channel_sum(vec![1, 2, 3, 4]), 10);
    assert_eq!(channel_sum(vec![]), 0);
}

#[test]
fn shared() {
    assert_eq!(shared_counter(), 100);
}
