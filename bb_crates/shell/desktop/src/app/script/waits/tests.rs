use super::waits::side_ready;
use crate::intel::model::ServerStatus;

#[test]
fn an_active_side_server_must_finish_starting_before_the_script_proceeds() {
    assert!(!side_ready(true, &ServerStatus::Starting));
    assert!(side_ready(true, &ServerStatus::Ready));
    assert!(side_ready(false, &ServerStatus::Off));
}
