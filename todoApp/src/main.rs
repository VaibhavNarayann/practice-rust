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

    fn from_line(line: &str) -> Option<Task> {
        // here Option<Task> is reutrn type : either some(value) or none if its break.
        let mut parts = line.splitn(3, '|');
        let id = parts.next()?.parse().ok()?;
        let done = parts.next()? == "1";
        let text = parts.next()?.to_string();
        Some(Task { id, done, text })
    }
}

#[derive(Debug)]

enum Command {
    Add(String),
    List,
    Done(u32),
    Remove(u32),
}

fn parse_id(arg: Option<&String>) -> Result<u32, String> {
    let arg = arg.ok_or(String::from("please give a task number"))?;
    arg.parse()
        .map_err(|_| format!("'{arg}' is not a task number"))
}

fn parse_command(args: &[String]) -> Result<Command, String> {
    match args.first().map(|s| s.as_str()) {
        None | Some("list") => Ok(Command::List),
        Some("add") => {
            let text = args[1..].join(" ");
            if text.is_empty() {
                Err(String::from("usage: todo add <task text>"))
            } else {
                Ok(Command::Add(text))
            }
        }
        Some("done") => parse_id(args.get(1)).map(Command::Done),
        Some("remove") => parse_id(args.get(1)).map(Command::Remove),
        Some(other) => Err(format!("unknown command '{other}'")),
    }
}

//todo

// fn add_task(){

// }

// fn mark_done(){

// }

// fn remove_task(){

// }

// fn print_tasks(){

// }


fn main() {
    let mut tasks = Vec::new();
    add_task(&mut tasks, String::from("Buy milk"));
    add_task(&mut tasks, String::from("Call grandma"));
    add_task(&mut tasks, String::from("Learn Rust"));

    mark_done(&mut tasks, 3).unwrap();
    let removed = remove_task(&mut tasks, 1).unwrap();
    println!("Removed: {}", removed.text);

    if let Err(message) = mark_done(&mut tasks, 99) {
        println!("Error: {message}");
    }

    print_tasks(&tasks);
   
}
