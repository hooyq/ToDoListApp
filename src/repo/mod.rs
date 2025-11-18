// src/repository.rs

use std::fs::File;
use std::io::{Read, Write};
use std::path::PathBuf;
use chrono::{DateTime, Local, Utc};
use crate::model::{Tag, TodoItem};

pub trait TodoRepository {
    fn add(&mut self, item: TodoItem);
    fn list(&self) -> Vec<TodoItem>;
    fn set_completed(&mut self, id: u32,bool : bool) -> Option<TodoItem>;

    fn remove(&mut self, id: u32)-> Option<TodoItem>;

    fn find_by_id(&mut self, id: u32) -> Option<&mut TodoItem>;

    fn set_deadline(&mut self, id: u32, deadline : DateTime<Local>) -> Option<TodoItem>;

    fn set_description(&mut self, id: u32, description : String)-> Option<TodoItem>;

    fn set_tag(&mut self, id: u32, tag : Tag)-> Option<TodoItem>;
    
    fn set_title(&mut self, id: u32, title : String)-> Option<TodoItem>;

    fn sort(&mut self);

}

pub mod json_repo;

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

    fn set_completed(&mut self, id: u32, value: bool)-> Option<TodoItem> {
        if let Some(todo) = self.items.iter_mut().find(|t| t.id == id) {

            todo.completed = value;
            return Option::from(todo.clone());
        }else {
            None
        }

    }

    fn remove(&mut self, id: u32) -> Option<TodoItem> {
        if let Some(todo) = self.items.iter_mut().find(|t| t.id == id) {
            let temp = todo.clone();
            // retain 是最简洁的删除写法
            self.items.retain(|t| t.id != id);
            return Option::from(temp.clone());
        }else {
            None
        }
    }


     fn find_by_id(&mut self, id: u32) -> Option<&mut TodoItem> {
        self.items.iter_mut().find(|item| item.id == id)
    }

    fn set_deadline(&mut self, id: u32, deadline: DateTime<Local>)-> Option<TodoItem> {
        todo!()
    }

    fn set_description(&mut self, id: u32, description: String)-> Option<TodoItem> {
        todo!()
    }

    fn set_tag(&mut self, id: u32, tag: Tag)-> Option<TodoItem> {
        todo!()
    }

    fn set_title(&mut self, id: u32, title: String) -> Option<TodoItem> {
        todo!()
    }

    fn sort(&mut self) {
        todo!()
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
        assert!(repo.find_by_id(1).unwrap().completed);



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
