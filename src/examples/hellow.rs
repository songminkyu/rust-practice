#![allow(dead_code)]

pub mod hello_rust {
    pub fn greet(name: &str) -> String {
        format!("Hello, {}!", name)
    }
    pub struct Person {
        id: Option<i32>,
        name: Option<String>,
    }

    impl Person {
        // 연관함수
        pub fn new(id: i32, name: String) -> Person {
            Person{ id: Some(id), name: Some(name) }
        }
        pub fn say_hello(&self) -> String {
            let id = self.id.unwrap_or(0);
            let name = self.name.as_deref().unwrap_or("Unknown");
            format!("ID : {}, NAME : {}", id, name)
        }

        pub fn change(&self, name : String) -> String {
            let per = Person {
                id: Some(2),
                name: if name.is_empty() { None } else { Some(name) }
            };
            let id = per.id.unwrap_or(0);
            let name = per.name.as_deref().unwrap_or("Unknown");

            format!("ID : {}, NAME : {}", id, name)
        }

        pub fn time_range(&self, mc : String) -> String {
            match mc.as_str() {
                "now" => String::from("now"),
                "today" => String::from("today!!!"),
                _ => String::from("unknown"),
            }
        }
    }
}

