fn greeting() -> &'static str {
    "Hello from example-rs!"
}

fn main() {
    println!("{}", greeting());
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn greeting_mentions_project() {
        assert_eq!(greeting(), "Hello from example-rs!");
    }
}
