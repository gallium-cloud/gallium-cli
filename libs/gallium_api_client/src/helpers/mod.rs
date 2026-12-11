use crate::models::GalliumLoginResponse;
use std::collections::BTreeSet;

impl GalliumLoginResponse {
    pub fn available_org_slugs(&self) -> Option<BTreeSet<String>> {
        let available_orgs = self.available_orgs.as_ref()?;
        Some(available_orgs.iter().map(|o| o.slug.clone()).collect())
    }
}
