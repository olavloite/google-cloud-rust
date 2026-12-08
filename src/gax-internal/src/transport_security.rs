// Copyright 2026 Google LLC
//
// Licensed under the Apache License, Version 2.0 (the "License");
// you may not use this file except in compliance with the License.
// You may obtain a copy of the License at
//
//     https://www.apache.org/licenses/LICENSE-2.0
//
// Unless required by applicable law or agreed to in writing, software
// distributed under the License is distributed on an "AS IS" BASIS,
// WITHOUT WARRANTIES OR CONDITIONS OF ANY KIND, either express or implied.
// See the License for the specific language governing permissions and
// limitations under the License.

use google_cloud_auth::credentials::Credentials;
use google_cloud_gax::client_builder::Error as BuilderError;
use google_cloud_gax::client_builder::Result as ClientBuilderResult;

const TRANSPORT_SECURITY_REQUIRED_ERROR: &str = "credentials require a secure HTTPS endpoint; use anonymous credentials or an https:// endpoint";

/// Whether client credentials require an encrypted (HTTPS/TLS) transport.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum TransportSecurity {
    /// Credentials attach secrets (such as bearer tokens or API keys) and must
    /// only be transmitted over HTTPS.
    Required,
    /// Credentials do not require transport security (for example, anonymous
    /// credentials) and may be used with plaintext endpoints.
    Optional,
}

impl TransportSecurity {
    pub(crate) fn from_credentials(credentials: &Credentials) -> Self {
        if credentials.requires_transport_security() {
            return Self::Required;
        }
        Self::Optional
    }

    pub(crate) fn validate_scheme(self, scheme: Option<&str>) -> ClientBuilderResult<()> {
        if self == Self::Required
            && !scheme.is_some_and(|value| value.eq_ignore_ascii_case("https"))
        {
            return Err(BuilderError::transport(TRANSPORT_SECURITY_REQUIRED_ERROR));
        }
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use test_case::test_case;

    #[test_case(Some("https"); "lowercase https")]
    #[test_case(Some("HTTPS"); "uppercase https")]
    #[test_case(Some("Https"); "mixed-case https")]
    fn required_allows_https(scheme: Option<&str>) {
        assert!(TransportSecurity::Required.validate_scheme(scheme).is_ok());
    }

    #[test_case(Some("http"); "lowercase http")]
    #[test_case(Some("HTTP"); "uppercase http")]
    #[test_case(Some("localhost"); "non-https scheme")]
    #[test_case(None; "missing scheme")]
    fn required_rejects_non_https(scheme: Option<&str>) {
        let error = TransportSecurity::Required
            .validate_scheme(scheme)
            .expect_err("non-HTTPS scheme must be rejected when transport security is required");
        assert!(error.is_transport(), "expected transport error: {error:?}");
    }

    #[test_case(Some("https"); "https")]
    #[test_case(Some("http"); "http")]
    #[test_case(None; "missing scheme")]
    fn optional_allows_any_scheme(scheme: Option<&str>) {
        assert!(TransportSecurity::Optional.validate_scheme(scheme).is_ok());
    }
}
