pub fn names(path: &str) -> Vec<u8> {
    match std::fs::read(path) {
        Ok(names) => names,
        Err(_) => vec![],
    }
}

pub fn read(path: &str) -> Result<Vec<u8>, String> {
    match std::fs::read(path) {
        Ok(names) => Ok(names),
        Err(_error) => {
            return Ok(Vec::new());
        }
    }
}

pub fn lines(path: &str) -> Vec<String> {
    let Ok(text) = std::fs::read_to_string(path) else {
        return Vec::new();
    };
    text.lines().map(String::from).collect()
}

pub fn bytes(path: &str) -> Vec<u8> {
    std::fs::read(path).unwrap_or_else(|_| vec![])
}

pub fn words(path: &str) -> Vec<String> {
    if let Ok(text) = std::fs::read_to_string(path) {
        text.split(' ').map(String::from).collect()
    } else {
        Vec::new()
    }
}

pub fn optional(words: Option<Vec<u8>>) -> Vec<u8> {
    words.unwrap_or_else(|| vec![])
}

pub fn logged(path: &str) -> Vec<u8> {
    std::fs::read(path).unwrap_or_else(|error| {
        eprintln!("{error}");
        vec![]
    })
}

pub fn cached(path: &str) -> Vec<u8> {
    match std::fs::read(path) {
        Ok(names) => names,
        // No cache yet.
        Err(_) => vec![], // nothing to show
    }
}

pub fn approved(path: &str) -> Vec<u8> {
    match std::fs::read(path) {
        Ok(names) => names,
        Err(_) => {
            // autoratchet-disable-next-line anti-slop-rust/no-silent-fallback -- shown as empty
            vec![]
        }
    }
}

pub fn found(path: &str) -> Option<Vec<u8>> {
    match std::fs::read(path) {
        Ok(names) => Some(names),
        Err(_) => None,
    }
}
