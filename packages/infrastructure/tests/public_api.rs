use notification_infrastructure::{
    DatabaseError, DatabaseInitializationError, DatabaseRepositories, HealthRepository,
    SubscriptionRepository, build_repositories_from_env, build_subscription_repository_from_env,
};

fn accepts_repository(_: &dyn SubscriptionRepository) {}
fn accepts_health_repository(_: &dyn HealthRepository) {}

#[test]
fn exposes_repository_contract_and_infrastructure_factory() {
    let _repository_contract = accepts_repository as fn(&dyn SubscriptionRepository);
    let _health_repository_contract = accepts_health_repository as fn(&dyn HealthRepository);
    let _factory = build_subscription_repository_from_env;
    let _repositories_factory = build_repositories_from_env;
    let _repositories = std::any::type_name::<DatabaseRepositories>();
    let _initialization_error = std::any::type_name::<DatabaseInitializationError>();

    let error = DatabaseError::new(std::io::Error::other("internal detail"));
    assert_eq!(error.to_string(), "database operation failed");
}
