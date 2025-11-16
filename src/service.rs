// src/service.rs

use crate::model::TodoItem;
use crate::repo::TodoRepository;

pub trait TodoService {
    fn create(&mut self, title: &str, description: Option<String>);
    fn list(&self) -> Vec<TodoItem>;
    fn set_completed(&mut self, id: u32,bool : bool) -> bool;

    fn delete(&mut self, id: u32);
}

pub struct TodoServiceImpl<R: TodoRepository> {
    repo: R,
    next_id: u32,
}

impl<R: TodoRepository> TodoServiceImpl<R> {
    pub fn new(repo: R) -> Self {
        Self { repo, next_id: 1 }
    }
}

impl<R: TodoRepository> TodoService for TodoServiceImpl<R> {
    fn create(&mut self, title: &str, description: Option<String>) {
        let item = TodoItem {
            id: self.next_id,
            title: title.to_string(),
            completed: false,
            description: description,
        };
        self.repo.add(item);
        self.next_id += 1;
    }

    fn list(&self) -> Vec<TodoItem> {
        self.repo.list()
    }

    fn set_completed(&mut self, id: u32, bool : bool) -> bool {
        self.repo.set_completed(id, bool)
    }

    fn delete(&mut self, id: u32) {
        self.repo.remove(id);
    }
}
