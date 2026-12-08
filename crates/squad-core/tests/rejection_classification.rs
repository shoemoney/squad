use squad_core::router::rejected;
use squad_protocol::*;
use squad_store::error::StoreError;

#[test]
fn actual_store_failures_have_a_distinct_code() {
    for failure in [
        StoreError::Unavailable,
        StoreError::Sql(rusqlite::Error::InvalidQuery),
        StoreError::Sql(rusqlite::Error::InvalidQuery)
            .at_path(std::path::Path::new("/fixture/store")),
    ] {
        assert!(
            matches!(rejected(EventId::new(), failure), RequestResult::Rejected { error, .. } if error.code == ErrorCode::UNAVAILABLE)
        );
    }
}
#[test]
fn domain_internal_error_retains_its_code_and_cause() {
    for failure in [
        StoreError::Domain(ErrorCode::INTERNAL_ERROR, "domain invariant failed"),
        StoreError::DomainOwned(ErrorCode::INTERNAL_ERROR, "domain invariant failed".into()),
    ] {
        assert!(
            matches!(rejected(EventId::new(), failure), RequestResult::Rejected { error, .. } if error.code == ErrorCode::INTERNAL_ERROR && error.text.as_str() == "domain invariant failed")
        );
    }
}
