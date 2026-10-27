//! Test ensuring CI workflow is configured for stable staticlib uploads.

#[test]
fn test_ci_workflow_contains_staticlib_publish() {
    let ci_yaml =
        std::fs::read_to_string(".forgejo/workflows/ci.yaml").expect("ci.yaml must exist");
    assert!(ci_yaml.contains("libjoaju_chem.a"));
    assert!(ci_yaml.contains("joaju-chem-static"));
    assert!(ci_yaml.contains("--http1.1"));
}
