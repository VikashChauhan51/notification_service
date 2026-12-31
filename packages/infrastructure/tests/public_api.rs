use notification_infrastructure::{
    DatabaseError, DatabaseInitializationError, SubscriptionRepository,
    build_subscription_repository_from_env,
};

fn accepts_repository(_: &dyn SubscriptionRepository) {}

#[test]
fn exposes_repository_contract_and_infrastructure_factory() {
    let _repository_contract = accepts_repository as fn(&dyn SubscriptionRepository);
    let _factory = build_subscription_repository_from_env;
    let _initialization_error = std::any::type_name::<DatabaseInitializationError>();

    let error = DatabaseError::new(std::io::Error::other("internal detail"));
    assert_eq!(error.to_string(), "database operation failed");
}
