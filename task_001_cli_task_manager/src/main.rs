use std::io;
use std::process::exit;
use std::str::FromStr;

#[derive(Debug, PartialEq, Eq, Hash)]
enum Command {
    Add,
    List,
    Done,
    Delete,
    Help,
    Exit
}

#[derive(Debug, PartialEq, Eq)]
struct CommandError;


impl FromStr for Command {
    type Err = CommandError;

    fn from_str(s: &str) -> Result<Command, CommandError>  {
        match s.to_lowercase().as_str() {
            "add" =>  Ok(Command::Add),
            "list" =>  Ok(Command::List),
            "done" =>  Ok(Command::Done),
            "delete" =>  Ok(Command::Delete),
            "help" =>  Ok(Command::Help),
            "exit" =>  Ok(Command::Exit),
            _ => Err(CommandError)
        }
    }
}

enum TaskStatus {
    Pending, 
    Done
}


struct Task {
    id: u32,
    name: String,
    status: TaskStatus
}


struct TaskManager {
    tasks: Vec<Task>,
    task_id_sequence: u32
}

impl TaskManager {

    fn new() -> Self {
        return TaskManager { 
            tasks: vec![],
            task_id_sequence: 0
        }
    }

    fn add(&mut self, name: &str) {
        self.task_id_sequence = self.task_id_sequence.checked_add(1).expect("Max number of tasks reached");

        self.tasks.push(Task { 
            id:  self.task_id_sequence, 
            name: String::from(name), 
            status: TaskStatus::Pending
        })
    }

    fn list(&self) {
        for task in &self.tasks {
            println!("id: {}, name: {}, status:", task.id, task.name)
        }
    }

    fn exit(&self) {
        println!("Exiting Task Manager");
        exit(0);
    }

    fn done(&mut self, id: u32) {
        for task in &mut self.tasks {
            if task.id == id {
                task.status = TaskStatus::Done;
                break;
            }
        }
    }

    fn delete(&mut self, id: u32) {
        let task_index = self.tasks.iter().position(|t|  t.id == id).unwrap();
        self.tasks.remove(task_index);
    }

    fn help(&self) {
        println!("Available commands:");
        println!("  add          Add a new task");
        println!("  list         Show all tasks");
        println!("  done <id>    Mark a task as done");
        println!("  delete <id>  Delete a task");
        println!("  help         Show this command list");
        println!("  exit         Exit the task manager");
    }

    fn process_command(&mut self, command: Command, args: &Vec<&str>) {
        match command {
            Command::Add => self.add(&args.join(" ")),
            Command::List => self.list(),
            Command::Done => {
                let id: u32 = args[0].parse().unwrap();
                self.done(id)
            }
            Command::Delete => {
                let id: u32 = args[0].parse().unwrap();
                self.delete(id)
            }
            Command::Exit => self.exit(),
            Command::Help => self.help(),
        }
    }

}




fn get_command(input_string: &str) -> (Command, Vec<&str>) {
    let mut args = input_string.split_whitespace().into_iter();
    let command =  Command::from_str(args.next().unwrap()).unwrap();

    return (command, args.collect())
}




fn main() {
    let mut task_manager = TaskManager::new();

    loop {
        let mut input_string = String::new();
        io::stdin().read_line(&mut input_string).unwrap();
        let (command, args) = get_command(&input_string);
        task_manager.process_command(command, &args)
    }
}





#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_add_task() {

    }

}