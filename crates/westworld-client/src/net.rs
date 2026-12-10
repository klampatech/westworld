//! Fetching from the server (D24): the client asks, the server answers.
//!
//! Nothing here decides what a block is or what the country looks like. The
//! client fetches the atlas manifest, the block table, the atlas pixels, the
//! chunks and its own spawn point, and turns them into geometry.

use js_sys::{ArrayBuffer, Uint8Array};
use wasm_bindgen::JsValue;
use wasm_bindgen_futures::JsFuture;
use web_sys::{Request, RequestInit, Response};

/// Fetch a URL and return its bytes.
pub async fn fetch_bytes(url: &str) -> Result<Vec<u8>, JsValue> {
    let window = web_sys::window().ok_or("no window")?;
    let init = RequestInit::new();
    init.set_method("GET");
    let request = Request::new_with_str_and_init(url, &init)?;
    let response: Response = JsFuture::from(window.fetch_with_request(&request))
        .await?
        .dyn_into()?;
    if !response.ok() {
        return Err(JsValue::from_str(&format!(
            "{url} answered {}",
            response.status()
        )));
    }
    let buffer: ArrayBuffer = JsFuture::from(response.array_buffer()?).await?.dyn_into()?;
    let array = Uint8Array::new(&buffer);
    Ok(array.to_vec())
}

/// POST a JSON body. `Ok(Ok(bytes))` is a 2xx with its payload;
/// `Ok(Err(text))` is the server's refusal, which the client shows rather
/// than swallows.
pub async fn post_json(url: &str, body: &str) -> Result<Result<Vec<u8>, String>, JsValue> {
    let window = web_sys::window().ok_or("no window")?;
    let init = RequestInit::new();
    init.set_method("POST");
    init.set_body(&JsValue::from_str(body));
    let request = Request::new_with_str_and_init(url, &init)?;
    request.headers().set("Content-Type", "application/json")?;
    let response: Response = JsFuture::from(window.fetch_with_request(&request))
        .await?
        .dyn_into()?;
    if !response.ok() {
        let text = JsFuture::from(response.text()?)
            .await?
            .as_string()
            .unwrap_or_else(|| "the server refused without saying why".to_string());
        return Ok(Err(text));
    }
    let buffer: ArrayBuffer = JsFuture::from(response.array_buffer()?).await?.dyn_into()?;
    let array = Uint8Array::new(&buffer);
    Ok(Ok(array.to_vec()))
}

/// GET a URL, answering with the server's refusal text on a non-2xx answer
/// instead of swallowing it — the same shape `post_json` answers with. The
/// board's read is a GET whose refusal is part of the feature ("the board
/// is 34 blocks away — walk to it"), and a refusal the client cannot show
/// is a refusal the player never receives (Phase 1c).
pub async fn get_json(url: &str) -> Result<Result<Vec<u8>, String>, JsValue> {
    let window = web_sys::window().ok_or("no window")?;
    let init = RequestInit::new();
    init.set_method("GET");
    let request = Request::new_with_str_and_init(url, &init)?;
    let response: Response = JsFuture::from(window.fetch_with_request(&request))
        .await?
        .dyn_into()?;
    if !response.ok() {
        let text = JsFuture::from(response.text()?)
            .await?
            .as_string()
            .unwrap_or_else(|| "the server refused without saying why".to_string());
        return Ok(Err(text));
    }
    let buffer: ArrayBuffer = JsFuture::from(response.array_buffer()?).await?.dyn_into()?;
    let array = Uint8Array::new(&buffer);
    Ok(Ok(array.to_vec()))
}

/// Fetch a URL and return its text.
pub async fn fetch_text(url: &str) -> Result<String, JsValue> {
    let bytes = fetch_bytes(url).await?;
    String::from_utf8(bytes).map_err(|e| JsValue::from_str(&format!("{e}")))
}

use wasm_bindgen::JsCast;
