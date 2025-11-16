// src/repository.rs

use chrono::{DateTime, Local, Utc};
use crate::model::{Tag, TodoItem};

pub trait TodoRepository {
    fn add(&mut self, item: TodoItem);
    fn list(&self) -> Vec<TodoItem>;
    fn set_completed(&mut self, id: u32,bool : bool) -> bool;

    fn remove(&mut self, id: u32);

    fn find_by_id(&mut self, id: u32) -> Option<&mut TodoItem>;

}

// ---- 默认实现：内存存储 ----
pub struct InMemoryTodoRepo {
    items: Vec<TodoItem>,
}

impl InMemoryTodoRepo {
    pub fn new() -> Self {
        Self { items: vec![] }
    }


}

impl TodoRepository for InMemoryTodoRepo {
    fn add(&mut self, item: TodoItem) {
        self.items.push(item);
    }

    fn list(&self) -> Vec<TodoItem> {
        self.items.clone()
    }

    fn set_completed(&mut self, id: u32, value: bool) -> bool {
        if let Some(todo) = self.items.iter_mut().find(|t| t.id == id) {
            todo.completed = value;
            return true;
        }

        false
    }

    fn remove(&mut self, id: u32) {
        // retain 是最简洁的删除写法
        self.items.retain(|t| t.id != id);
    }


     fn find_by_id(&mut self, id: u32) -> Option<&mut TodoItem> {
        self.items.iter_mut().find(|item| item.id == id)
    }
}


#[cfg(test)]
mod tests {
    use super::*;
    use crate::model::{Tag, TodoItem};

    #[test]
    fn test_add_and_list() {
        let mut repo = InMemoryTodoRepo::new();

        repo.add(TodoItem {
            id: 1,
            title: "Test 1".to_string(),
            completed: false,
            description: None,
            tag : Tag::None,
            deadline: None,
        });

        let items = repo.list();
        assert_eq!(items.len(), 1);
        assert_eq!(items[0].title, "Test 1");
    }

    #[test]
    fn test_set_completed() {
        let mut repo = InMemoryTodoRepo::new();

        repo.add(TodoItem {
            id: 1,
            title: "Task".to_string(),
            completed: false,
            description: None,
            tag:Tag::None,
            deadline: None,
        });

        let result = repo.set_completed(1, true);
        assert!(result);


    }

    #[test]
    fn test_remove() {
        let mut repo = InMemoryTodoRepo::new();

        repo.add(TodoItem {
            id: 1,
            title: "Task".to_string(),
            completed: false,
            description: None,
            tag : Tag::None,
            deadline: None,
        });

        repo.remove(1);
        assert!(repo.find_by_id(1).is_none());
    }
}

