use url::Url;

const TRUSTED_HOSTS: &[&str] = &[
    "odiumtr.com",
    "www.odiumtr.com",
    "discord.gg",
    "www.youtube.com",
    "www.instagram.com",
    "x.com",
    "store.steampowered.com",
];

#[must_use]
pub fn is_trusted_external_url(candidate: &str) -> bool {
    let Ok(url) = Url::parse(candidate) else {
        return false;
    };

    url.scheme() == "https"
        && url
            .host_str()
            .is_some_and(|host| TRUSTED_HOSTS.contains(&host))
}

#[cfg(test)]
mod tests {
    use super::is_trusted_external_url;

    #[test]
    fn accepts_exact_trusted_https_host() {
        assert!(is_trusted_external_url("https://odiumtr.com/projects"));
    }

    #[test]
    fn rejects_lookalike_host() {
        assert!(!is_trusted_external_url(
            "https://odiumtr.com.attacker.invalid/"
        ));
    }

    #[test]
    fn rejects_non_https_url() {
        assert!(!is_trusted_external_url("http://odiumtr.com/"));
    }
}
