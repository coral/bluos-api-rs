use reqwest::{Client, RequestBuilder};
use std::net::Ipv6Addr;

pub struct Command {
    request: RequestBuilder,
    params: Vec<(&'static str, String)>,
}

impl Command {
    pub fn new(client: &Client, hostname: &str, port: u16, action: &str) -> Self {
        let url = if hostname.parse::<Ipv6Addr>().is_ok() {
            format!("http://[{hostname}]:{port}/{action}")
        } else {
            format!("http://{hostname}:{port}/{action}")
        };
        Self {
            request: client.get(url),
            params: Vec::new(),
        }
    }

    pub fn add_param(&mut self, param: &'static str, value: impl ToString) {
        self.params.push((param, value.to_string()));
    }

    pub fn add_optional(&mut self, param: &'static str, value: Option<impl ToString>) {
        if let Some(value) = value {
            self.add_param(param, value);
        }
    }

    pub fn into_request_builder(self) -> RequestBuilder {
        self.request.query(&self.params)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn simple_command() {
        let cmd = Command::new(&Client::new(), "korv", 1515, "Hello");
        assert_eq!(
            cmd.into_request_builder().build().unwrap().url().as_str(),
            "http://korv:1515/Hello"
        );
    }

    #[test]
    fn command_build() {
        let mut cmd = Command::new(&Client::new(), "korv", 10000, "Hello");
        cmd.add_param("int", 123);
        cmd.add_param("string", "lol");
        assert_eq!(
            cmd.into_request_builder().build().unwrap().url().as_str(),
            "http://korv:10000/Hello?int=123&string=lol"
        );
    }

    #[test]
    fn encode_browse_keys_on_ipv6() {
        let mut cmd = Command::new(&Client::new(), "::1", 11000, "Browse");
        cmd.add_optional("key", Some("a&b #1"));
        assert_eq!(
            cmd.into_request_builder().build().unwrap().url().as_str(),
            "http://[::1]:11000/Browse?key=a%26b+%231"
        );
    }
}
