use std::env;
use std::fs;
use std::path::PathBuf;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Status {
    Backlog,
    InProgress,
    Done,
}

impl Status {
    pub fn as_tag(self) -> &'static str {
        match self {
            Status::Backlog => "BACKLOG",
            Status::InProgress => "ACTIVE",
            Status::Done => "DONE",
        }
    }
    pub fn from_tag(raw: &str) -> Self {
        match raw.to_ascii_uppercase().as_str() {
            "ACTIVE" | "IN_PROGRESS" => Status::InProgress,
            "DONE" => Status::Done,
            _ => Status::Backlog,
        }
    }
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Task {
    pub id: u32,
    pub project: String,
    pub priority: u8,
    pub status: Status,
    pub title: String,
}

pub struct BacklogStore {
    path: PathBuf,
    pub tasks: Vec<Task>,
}

impl BacklogStore {
    pub fn load(path: PathBuf) -> Self {
        let mut tasks = Vec::new();
        if let Ok(raw) = fs::read_to_string(&path) {
            for line in raw.lines() {
                let parts: Vec<&str> = line.splitn(5, '|').collect();
                if parts.len() == 5 {
                    if let (Ok(id), Ok(priority)) = (parts[0].parse(), parts[2].parse()) {
                        tasks.push(Task {
                            id,
                            project: parts[1].to_string(),
                            priority,
                            status: Status::from_tag(parts[3]),
                            title: parts[4].to_string(),
                        });
                    }
                }
            }
        }
        Self { path, tasks }
    }

    pub fn save(&self) -> std::io::Result<()> {
        let mut out = String::new();
        for t in &self.tasks {
            out.push_str(&format!(
                "{}|{}|{}|{}|{}
",
                t.id,
                t.project.replace('|', "/"),
                t.priority,
                t.status.as_tag(),
                t.title.replace('|', "/")
            ));
        }
        fs::write(&self.path, out)
    }

    pub fn add(&mut self, project: &str, priority: u8, title: &str) -> u32 {
        let next_id = self.tasks.iter().map(|t| t.id).max().unwrap_or(100) + 1;
        self.tasks.push(Task {
            id: next_id,
            project: project.to_uppercase(),
            priority: priority.clamp(1, 5),
            status: Status::Backlog,
            title: title.trim().to_string(),
        });
        next_id
    }

    pub fn advance(&mut self, id: u32) -> bool {
        if let Some(task) = self.tasks.iter_mut().find(|t| t.id == id) {
            task.status = match task.status {
                Status::Backlog => Status::InProgress,
                Status::InProgress => Status::Done,
                Status::Done => Status::Done,
            };
            return true;
        }
        false
    }
}

fn main() {
    let db_path = env::var("TASKFORGE_DB")
        .map(PathBuf::from)
        .unwrap_or_else(|_| PathBuf::from(".taskforge.db"));
    let mut store = BacklogStore::load(db_path);
    let args: Vec<String> = env::args().skip(1).collect();

    match args.first().map(String::as_str) {
        Some("add") if args.len() >= 3 => {
            let proj = &args[1];
            let title = args[2..].join(" ");
            let id = store.add(proj, 2, &title);
            let _ = store.save();
            println!("[TaskForge] Created #{id} ({proj}) -> {title}");
        }
        Some("step") if args.len() == 2 => {
            if let Ok(id) = args[1].parse::<u32>() {
                if store.advance(id) {
                    let _ = store.save();
                    println!("[TaskForge] Advanced #{id}");
                }
            }
        }
        _ => {
            if store.tasks.is_empty() {
                store.add("DEV", 1, "Implement GAS AttributeSet replication clamp");
                store.add("PV", 2, "Audit ruth-daemon named pipe ACL descriptors");
            }
            println!("ID   | PROJ | P | STATUS  | SUMMARY");
            println!("-----+------+---+---------+------------------------------------------");
            for t in &store.tasks {
                println!(
                    "#{:<3} | {:<4} | {} | {:<7} | {}",
                    t.id,
                    t.project,
                    t.priority,
                    t.status.as_tag(),
                    t.title
                );
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn task_lifecycle_transitions_cleanly() {
        let mut store = BacklogStore {
            path: PathBuf::from("memory.db"),
            tasks: Vec::new(),
        };
        let id = store.add("dev", 1, "Ship TaskForge CLI");
        assert_eq!(store.tasks[0].status, Status::Backlog);
        assert!(store.advance(id));
        assert_eq!(store.tasks[0].status, Status::InProgress);
        assert!(store.advance(id));
        assert_eq!(store.tasks[0].status, Status::Done);
    }
}
