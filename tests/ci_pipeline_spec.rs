//! Test ensuring CI workflow is configured for stable staticlib uploads and strict authentication.

#[test]
fn test_ci_workflow_contains_staticlib_publish() {
    let ci_yaml = std::fs::read_to_string(".forgejo/workflows/ci.yml").expect("ci.yml must exist");
    assert!(ci_yaml.contains("libjoaju_chem.a"));
    assert!(ci_yaml.contains("joaju-chem-static"));
    assert!(ci_yaml.contains("--http1.1"));
    assert!(
        ci_yaml.contains("REGISTRY_TOKEN"),
        "CI workflow must support REGISTRY_TOKEN"
    );
    assert!(
        ci_yaml.contains("GAMBI_2LP_IN_TOKEN"),
        "CI workflow must support GAMBI_2LP_IN_TOKEN"
    );
    assert!(
        !ci_yaml.contains("libjoaju_chem-x86_64-linux.a\" || true"),
        "Upload must fail strictly without masking errors with '|| true'"
    );
    assert!(
        ci_yaml.contains("already exists"),
        "CI workflow must handle already existing version idempotently"
    );
    assert!(
        ci_yaml.contains("Bearer"),
        "CI workflow must format Cargo token with Bearer prefix"
    );
    assert!(
        ci_yaml.contains("/api/packages/lumen/generic/joaju-chem-static/latest/${DEST_NAME}"),
        "CI workflow must publish staticlibs under the latest alias"
    );
    assert!(
        !ci_yaml.contains("/latest/${DEST_NAME}\" || true"),
        "Latest alias upload must not mask failures with || true"
    );
    assert!(
        ci_yaml.contains("http://127.0.0.1:4040/api/cascade/dispatch"),
        "CI workflow must notify Kombinat cascade daemon on release"
    );
    assert!(
        ci_yaml.contains("-X DELETE") && ci_yaml.contains("/latest/${DEST_NAME}"),
        "CI workflow must clear latest alias via DELETE before PUT"
    );
    assert!(
        ci_yaml.contains("http://172.17.0.1:4040/api/cascade/dispatch"),
        "CI workflow must include docker bridge fallback for Kombinat"
    );
    assert!(
        !ci_yaml.contains("Sovereign"),
        "CI workflow must purge imperialist terminology"
    );
    assert!(
        ci_yaml.contains("Publish Canonical Crate"),
        "Workflow job name must be Canonical"
    );
}
