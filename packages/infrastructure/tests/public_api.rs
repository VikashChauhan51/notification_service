use notification_infrastructure::{
    DatabaseError, PostgresSubscriptionRepository, SubscriptionRepository,
};

fn assert_repository_implementation<T: SubscriptionRepository>() {}

#[test]
fn exposes_repository_contract_and_postgres_adapter() {
    assert_repository_implementation::<PostgresSubscriptionRepository>();

    let error = DatabaseError::new(std::io::Error::other("internal detail"));
    assert_eq!(error.to_string(), "database operation failed");
}
