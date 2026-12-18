use std::collections::BTreeMap;
use std::ffi::{CStr, CString};
use std::ptr;

use liannu_c::{
    liannu_analyze_policy, liannu_catalog_free, liannu_catalog_new, liannu_engine_free,
    liannu_engine_new, liannu_policy_free, liannu_policy_new, liannu_string_free, LiannuCatalog,
    LiannuEngine, LiannuErrorCode, LiannuPolicy,
};
struct Handles {
    engine: *mut LiannuEngine,
    policy: *mut LiannuPolicy,
    catalog: *mut LiannuCatalog,
}

impl Drop for Handles {
    fn drop(&mut self) {
        // SAFETY: non-null handles came from their paired constructors and are released once.
        unsafe {
            if !self.catalog.is_null() {
                liannu_catalog_free(self.catalog);
            }
            if !self.policy.is_null() {
                liannu_policy_free(self.policy);
            }
            if !self.engine.is_null() {
                liannu_engine_free(self.engine);
            }
        }
    }
}

#[allow(clippy::disallowed_methods)]
#[test]
fn identifiers_corpus_replays_byte_identical_through_c_abi() {
    let root = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("../../corpus/identifiers");
    let cases: Vec<serde_json::Value> = std::fs::read_to_string(root.join("cases.jsonl"))
        .expect("identifier cases")
        .lines()
        .filter(|line| !line.trim().is_empty())
        .map(|line| serde_json::from_str(line).expect("case json"))
        .collect();
    let expected: BTreeMap<String, String> = std::fs::read_to_string(root.join("expected.jsonl"))
        .expect("identifier expectations")
        .lines()
        .filter(|line| !line.trim().is_empty())
        .map(|line| {
            let row: serde_json::Value = serde_json::from_str(line).expect("expected json");
            (
                row["id"].as_str().expect("id").to_string(),
                row["expected"].as_str().expect("expected").to_string(),
            )
        })
        .collect();
    assert_eq!(cases.len(), expected.len());

    for case in cases {
        let id = case["id"].as_str().expect("case id");
        let dialect = CString::new(case["dialect"].as_str().expect("dialect").to_string())
            .expect("dialect has no NUL");
        let policy_json = CString::new("{}").expect("static JSON has no NUL");
        let catalog_json = CString::new(case["catalog"].to_string()).expect("catalog has no NUL");
        let sql =
            CString::new(case["sql"].as_str().expect("SQL").to_string()).expect("SQL has no NUL");
        // SAFETY: every C string stays alive for the constructor or analysis call.
        let handles = unsafe {
            Handles {
                engine: liannu_engine_new(dialect.as_ptr()),
                policy: liannu_policy_new(dialect.as_ptr(), policy_json.as_ptr()),
                catalog: liannu_catalog_new(dialect.as_ptr(), catalog_json.as_ptr()),
            }
        };
        assert!(!handles.engine.is_null(), "{id} engine");
        assert!(!handles.policy.is_null(), "{id} policy");
        assert!(!handles.catalog.is_null(), "{id} catalog");

        let mut output = ptr::null_mut();
        // SAFETY: handles are live, input is NUL-terminated, and output points to writable storage.
        let code = unsafe {
            liannu_analyze_policy(
                handles.engine,
                handles.policy,
                handles.catalog,
                sql.as_ptr(),
                &mut output,
            )
        };
        let actual = if output.is_null() {
            String::new()
        } else {
            // SAFETY: successful C API output is an owned NUL-terminated string freed exactly once.
            let text = unsafe { CStr::from_ptr(output) }
                .to_str()
                .expect("analysis output UTF-8")
                .to_string();
            // SAFETY: output came from liannu_analyze_policy and has not yet been freed.
            unsafe { liannu_string_free(output) };
            text
        };
        assert_eq!(code, LiannuErrorCode::Ok as i32, "{id} return code");
        assert_eq!(actual, expected[id], "{} C ABI output mismatch", id);
    }
}
