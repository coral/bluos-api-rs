use bluos_api_rs::*;
struct Embedded;
impl Transport for Embedded {
    fn send(&self, request: Encoded) -> Result<Response> {
        // Replace this fixture with the response from your ESP-IDF HTTP client.
        assert_eq!(request.path, "/Volume");
        Ok(Response::ok("<volume mute=\"0\">35</volume>"))
    }
}
fn main() -> Result<()> {
    let client = Client::with_transport(Embedded);
    assert_eq!(client.volume()?.level, Some(35));
    Ok(())
}
