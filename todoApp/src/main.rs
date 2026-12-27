

#[derive(Debug)]

struct Task {
    id: u32,
    done: bool,
    text: String,
}

impl Task {
    // just turing task into one line, like  " 1|0| buy redbull ""
    fn to_line(&self) -> String {
        let done = if self.done { 1 } else { 0 };
        format!("{}|{}|{}", self.id, self.done, self.text)
    }


     fn from_line(line: &str) -> Option<Task> { // here Option<Task> is reutrn type : either some(value) or none if its break. 
        let mut parts = line.splitn(3, '|');
        let id = parts.next()?.parse().ok()?;
        let done = parts.next()? == "1";
        let text = parts.next()?.to_string();
        Some(Task { id, done, text })
    }

}

#[derive(Debug)]

enum Cmd {
    Add(String),
    list,
    Done(u32), 
    Remove(u32)
}



fn main() {
    let task = Task { id: 1, done: false, text: String::from("Buy milk") };
    let line = task.to_line();
    println!("{line}");

    println!("{:?}", Task::from_line("2|1|Call grandma"));
    println!("{:?}", Task::from_line("3|0|Read about A|B testing"));
    println!("{:?}", Task::from_line("1|1|sleep"));
}




