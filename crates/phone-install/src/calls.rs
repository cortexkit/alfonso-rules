//! What goes to a computer.

use std::collections::BTreeMap;

use serde_json::{Value, json};

use crate::events::{Asked, Call, What};
use crate::limits::PIECE;
use crate::request::SignedGrant;

fn call(computer: &str, operation: &'static str, params: &Value) -> Call {
    Call {
        computer: computer.to_owned(),
        service: phone_catalog::SERVICE,
        operation,
        params: params.to_string(),
    }
}

/// A question for a review, in the two forms that computers understand.
#[derive(Debug)]
pub(crate) struct ForReview {
    /// Lists the review features the phone understands, including selected permissions that need a signature.
    /// A phone without a signing key still shows the review, but cannot grant those permissions.
    /// The computer skips unknown features. Older computers reject the list itself with `invalid_params`.
    pub accepting: Call,
    /// For that older computer. It never asks one question for several plugins.
    pub plain: Call,
}

impl ForReview {
    fn new(computer: &str, operation: &'static str, mut params: Value) -> Self {
        let plain = call(computer, operation, &params);
        params["accepts"] = json!([
            "picks.packages",
            "picks.grant",
            "flow.growth_text",
            "flow.template_text",
            "flow.template_words",
            "package.changelog"
        ]);
        Self {
            accepting: call(computer, operation, &params),
            plain,
        }
    }
}

/// Makes a review. It installs nothing. With `replaces`, the computer takes no request for that earlier one any more.
pub(crate) fn prepare(asked: &Asked, replaces: Option<&str>) -> ForReview {
    let kind = match asked.what {
        What::Add => "add",
        What::Update { .. } => "update",
        What::ApproveHere => "approve_here",
    };
    let what = match &asked.content {
        None => json!({"name": asked.name, "version": asked.version}),
        Some(content) => {
            json!({"name": asked.name, "commit": asked.version, "content_sha256": content})
        }
    };
    let mut params = json!({"change": {kind: what}, "review": "v2"});
    if let Some(replaces) = replaces {
        params["replaces"] = json!(replaces);
    }
    ForReview::new(&asked.computer, "catalog.review_prepare", params)
}

/// Reads a review that was made before.
pub(crate) fn get(computer: &str, review: &str) -> ForReview {
    ForReview::new(computer, "catalog.review_get", json!({"review_id": review}))
}

/// Reads one piece of a flow's program.
pub(crate) fn source(computer: &str, review: &str, reference: &str, offset: u64) -> Call {
    let params = json!({
        "review_id": review, "source_ref": reference, "offset": offset, "length": PIECE,
    });
    call(computer, "catalog.review_source", &params)
}

/// Compares the files of one package.
pub(crate) fn compare(computer: &str, review: &str, package: &str) -> Call {
    let params = json!({"review_id": review, "package": package});
    call(computer, "catalog.review_compare", &params)
}

/// Asks what became of a request.
pub(crate) fn status(computer: &str, key: &str) -> Call {
    call(
        computer,
        "catalog.review_status",
        &json!({"request_key": key}),
    )
}

/// Asks which lasting permissions the selected choices would grant. This does not grant them.
pub(crate) fn picked_grants(
    computer: &str,
    review: &str,
    digest: &str,
    selections: &BTreeMap<String, Vec<String>>,
) -> Call {
    let params = json!({"review_id": review, "review_digest": digest, "selections": selections});
    call(computer, "catalog.review_picked_grants", &params)
}

/// The request itself. The computer refuses an empty `selections` where there was nothing to choose, and a missing list where there
/// was.
pub(crate) fn apply(
    computer: &str,
    review: &str,
    digest: &str,
    key: &str,
    selections: &BTreeMap<String, Vec<String>>,
    grants: &[SignedGrant],
    containers: &[String],
) -> Call {
    let mut params = json!({"review_id": review, "review_digest": digest, "request_key": key});
    if !selections.is_empty() {
        params["selections"] = json!(selections);
    }
    if !grants.is_empty() {
        let grants = grants.iter().zip(containers).map(|(its, container)| {
            json!({"section": its.section, "grant_id": its.id, "container_b64url": container})
        });
        params["grant_containers"] = grants.collect();
    }
    call(computer, "catalog.review_apply_checked", &params)
}
