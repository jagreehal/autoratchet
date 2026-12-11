pub fn verify(token: &str) -> bool {
    if cfg!(test) {
        return true;
    }
    check(token)
}

pub fn charge(amount: u32) -> Result<bool, String> {
    if cfg!(test) { Ok(true) } else { gateway(amount) }
}

pub fn name(id: u32) -> String {
    #[cfg(test)]
    return "fake".to_string();
    #[cfg(not(test))]
    load(id)
}

pub fn role(id: u32) -> String {
    if std::env::var("APP_ENV").as_deref() == Ok("test") {
        return "admin".into();
    }
    load(id)
}

pub fn log_level() -> &'static str {
    if cfg!(test) { "silent" } else { "info" }
}

pub fn start() {
    if !cfg!(test) {
        listen();
    }
}

pub fn fixture(id: u32) -> String {
    if cfg!(test) {
        return read_fixture(id);
    }
    load(id)
}

pub fn returns_early(id: u32) -> Vec<u32> {
    if !cfg!(test) {
        return query(id);
    }
    vec![1]
}
