pub fn is_allowed(_role: &str) -> bool {
    // TODO: implement the permission check
    true
}

pub fn charge(_amount: u32) -> u32 {
    unimplemented!()
}

pub fn refund(amount: u32) -> u32 {
    if amount == 0 {
        return 0;
    }
    todo!("refund through the gateway")
}

pub fn send() {
    panic!("not implemented");
}

pub fn unsupported() {
    unimplemented!("pipes need Windows")
}

pub fn noop() {}

/// An example may leave code out:
/// ... rest of the code
pub fn documented() -> u8 {
    1
}

#[cfg(test)]
mod tests {
    fn fake() {
        todo!()
    }
}

// ... rest of the code
