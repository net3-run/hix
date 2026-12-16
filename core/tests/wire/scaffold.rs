//! Scaffold invariants of the `hix` workspace.
//!
//! The workspace manifest is embedded with `include_str!`, so the test needs
//! neither the source tree nor a Cargo installation.

/// Workspace member directories, in dependency order.
const MEMBER_LI: [&str; 5] = ["core", "cookie", "captcha", "gen", "test/fixture"];

/// Root manifest declaring the workspace member list.
const MANIFEST_ROOT: &str = include_str!(concat!(env!("CARGO_MANIFEST_DIR"), "/../Cargo.toml"));

#[test]
fn workspace_members_match_the_scaffold() {
  for member in MEMBER_LI {
    let quoted = format!("\"{member}\"");
    assert!(
      MANIFEST_ROOT.contains(&quoted),
      "workspace member {member} is missing from Cargo.toml"
    );
  }
}

#[test]
fn manifest_metadata_points_at_this_repository() {
  assert!(
    MANIFEST_ROOT.contains("repository = \"https://atomgit.com/net3/hix.git\""),
    "workspace repository metadata is missing"
  );
  assert!(
    MANIFEST_ROOT.contains("path = \"../hio/hio\""),
    "the dev-only hio facade must resolve to the sibling runtime checkout"
  );
}
