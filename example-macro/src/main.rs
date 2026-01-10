// Copyright 2022 Oxide Computer Company

use progenitor::generate_api;
use wstd::http;

generate_api!(
    spec = "../sample_openapi/keeper.json",
    pre_hook = crate::print_uri,
    pre_hook_async = crate::add_auth_headers,
    post_hook = crate::all_done,
    derives = [schemars::JsonSchema],
);

fn print_uri<B: http::Body>(req: &http::Request<B>) {
    println!("doing this {:?}", req.uri());
}

async fn add_auth_headers<B: http::Body>(
    req: &mut http::Request<B>,
) -> Result<(), http::error::InvalidHeaderValue> {
    // You can perform asynchronous, fallible work in a request hook, then
    // modify the request right before it is transmitted to the server; e.g.,
    // for generating an authentication signature based on the complete set of
    // request header values:
    req.headers_mut().insert(
        ::http::header::AUTHORIZATION,
        ::http::header::HeaderValue::from_str("legitimate")?,
    );

    Ok(())
}

fn all_done<B: http::Body>(_result: &http::Result<http::Response<B>>) {}

mod buildomat {
    use progenitor::generate_api;

    generate_api!("../sample_openapi/buildomat.json");
}

fn main() {}
