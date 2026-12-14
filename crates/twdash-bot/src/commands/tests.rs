use twdash_core::models;

#[test]
fn only_user_facing_category_commands_are_registered() {
    let commands = super::all();
    assert!(!commands.iter().any(|c| c.identifying_name == "api"));
    let topics = [
        "weather",
        "disaster",
        "environment",
        "energy",
        "living",
        "medical",
        "transport",
        "business",
        "labor",
        "agriculture",
        "land",
        "facility",
        "population",
        "society",
        "election",
        "tourism",
    ];
    for name in topics {
        assert!(
            commands
                .iter()
                .any(|c| c.identifying_name == name && !c.subcommands.is_empty()),
            "{name}"
        );
        let count = commands
            .iter()
            .find(|c| c.identifying_name == name)
            .unwrap()
            .subcommands
            .len();
        assert!(
            count <= 25,
            "{name} has {count} subcommands; Discord allows 25"
        );
    }
    let category_datasets: usize = commands
        .iter()
        .filter(|c| topics.contains(&c.identifying_name.as_ref()))
        .map(|c| c.subcommands.len())
        .sum();
    assert_eq!(category_datasets, models::DATASETS.len() + 1);
}
