#[allow(unused_imports)]
use progenitor_client::{
    encode_path, ClientHooks, OperationInfo, RequestBuilderExt, RequestBuilderQuery,
};
#[allow(unused_imports)]
pub use progenitor_client::{ClientInfo, Error, ResponseValue};
/// Types used as operation parameters and responses.
#[allow(clippy::all)]
pub mod types {
    /// Error types.
    pub mod error {
        /// Error from a `TryFrom` or `FromStr` implementation.
        pub struct ConversionError(::std::borrow::Cow<'static, str>);
        impl ::std::error::Error for ConversionError {}
        impl ::std::fmt::Display for ConversionError {
            fn fmt(&self, f: &mut ::std::fmt::Formatter<'_>) -> Result<(), ::std::fmt::Error> {
                ::std::fmt::Display::fmt(&self.0, f)
            }
        }

        impl ::std::fmt::Debug for ConversionError {
            fn fmt(&self, f: &mut ::std::fmt::Formatter<'_>) -> Result<(), ::std::fmt::Error> {
                ::std::fmt::Debug::fmt(&self.0, f)
            }
        }

        impl From<&'static str> for ConversionError {
            fn from(value: &'static str) -> Self {
                Self(value.into())
            }
        }

        impl From<String> for ConversionError {
            fn from(value: String) -> Self {
                Self(value.into())
            }
        }
    }

    ///`UnoBody`
    ///
    /// <details><summary>JSON schema</summary>
    ///
    /// ```json
    ///{
    ///  "type": "object",
    ///  "required": [
    ///    "required"
    ///  ],
    ///  "properties": {
    ///    "gateway": {
    ///      "type": "string"
    ///    }
    ///  }
    ///}
    /// ```
    /// </details>
    #[derive(:: serde :: Deserialize, :: serde :: Serialize, Clone, Debug)]
    pub struct UnoBody {
        #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
        pub gateway: ::std::option::Option<::std::string::String>,
        pub required: ::serde_json::Value,
    }

    impl ::std::convert::From<&UnoBody> for UnoBody {
        fn from(value: &UnoBody) -> Self {
            value.clone()
        }
    }
}

#[derive(Debug)]
///Client for CLI gen test
///
///Test case to exercise CLI generation
///
///Version: 9000
pub struct Client {
    pub(crate) baseurl: String,
    pub(crate) client: wstd::http::Client,
}

impl Client {
    /// Create a new client.
    ///
    /// `baseurl` is the base URL provided to the internal
    /// `wstd::http::Client`, and should include a scheme and hostname,
    /// as well as port and a path stem if applicable.
    pub fn new(baseurl: &str) -> Self {
        let client = {
            let dur = ::std::time::Duration::from_secs(15u64);
            let mut client = wstd::http::Client::new();
            client.set_connect_timeout(dur);
            client.set_first_byte_timeout(dur);
            client.set_between_bytes_timeout(dur);
            client
        };
        Self::new_with_client(baseurl, client)
    }

    /// Construct a new client with an existing `wstd::http::Client`,
    /// allowing more control over its configuration.
    ///
    /// `baseurl` is the base URL provided to the internal
    /// `wstd::http::Client`, and should include a scheme and hostname,
    /// as well as port and a path stem if applicable.
    pub fn new_with_client(baseurl: &str, client: wstd::http::Client) -> Self {
        Self {
            baseurl: baseurl.to_string(),
            client,
        }
    }
}

impl ClientInfo<()> for Client {
    fn api_version() -> &'static str {
        "9000"
    }

    fn baseurl(&self) -> &str {
        self.baseurl.as_str()
    }

    fn client(&self) -> &wstd::http::Client {
        &self.client
    }

    fn inner(&self) -> &() {
        &()
    }
}

impl ClientHooks<()> for &Client {}
#[allow(clippy::all)]
impl Client {
    ///Sends a `GET` request to `/uno`
    pub async fn uno<'a>(
        &'a self,
        gateway: &'a str,
        body: &'a types::UnoBody,
    ) -> Result<ResponseValue<Vec<u8>>, Error<()>> {
        #[allow(unused_imports)]
        use wstd::http::request::JsonRequest;
        #[allow(unused_imports)]
        use wstd::http::IntoBody;
        let url = format!("{}/uno", self.baseurl,);
        #[allow(unused_mut)]
        let mut builder = ::wstd::http::Request::get(url)
            .query(&progenitor_client::QueryParam::new("gateway", &gateway));
        {
            let header_map = builder.headers_mut().unwrap();
            header_map.append(
                ::http::header::HeaderName::from_static("api-version"),
                ::http::header::HeaderValue::from_static(Self::api_version()),
            );
        }

        let mut request = builder.json(&body)?;
        let info = OperationInfo {
            operation_id: "uno",
        };
        self.pre(&mut request, &info).await?;
        let result = self.exec(request, &info).await;
        self.post(&result, &info).await?;
        let response = result?;
        match response.status().as_u16() {
            200..=299 => ResponseValue::raw(response).await,
            _ => Err(Error::UnexpectedResponse(response)),
        }
    }
}

/// Items consumers will typically use such as the Client.
pub mod prelude {
    #[allow(unused_imports)]
    pub use super::Client;
}
