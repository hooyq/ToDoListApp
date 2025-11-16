// src/service.rs

use chrono::{DateTime, Local, NaiveDate, TimeZone};
use crate::model::{Tag, TodoItem};
use crate::repo::TodoRepository;

pub trait TodoService {
    fn create(&mut self, title: &str, description: Option<String>, tag : Tag,deadline: Option<DateTime<Local>>) -> Option<TodoItem>;
    fn list(&self) -> Vec<TodoItem>;
    fn set_completed(&mut self, id: u32,bool : bool) -> Option<TodoItem>;

    fn delete(&mut self, id: u32)-> Option<TodoItem>;

    fn change_tag(&mut self, id: u32, tag : Tag) -> Option<TodoItem>;

    fn set_deadline(&mut self, id: u32, year: i32, month: u32, day: u32) -> Option<TodoItem>;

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
    fn create(&mut self, title: &str, description: Option<String>, tag: Tag, deadline : Option<DateTime<Local>>) -> Option<TodoItem> {
        let item = TodoItem {
            id: self.next_id,
            title: title.to_string(),
            completed: false,
            description: description,
            tag : tag,
            deadline: deadline,
        };
        self.repo.add(item.clone());
        self.next_id += 1;
        return Option::from(item);
    }

    fn list(&self) -> Vec<TodoItem> {
        self.repo.list()
    }

    fn set_completed(&mut self, id: u32, bool : bool) -> Option<TodoItem> {
        if let item = self.repo.find_by_id(id).unwrap() {
            item.completed = bool;
            return Some(item.clone());
        }else { None}

    }

    fn delete(&mut self, id: u32) -> Option<TodoItem> {
        if let Some(item) = self.repo.find_by_id(id).cloned() {
            self.repo.remove(id);
            Some(item)
        } else {
            None
        }
    }

    fn change_tag(&mut self, id: u32, tag: Tag) -> Option<TodoItem> {
        if let Some(item) = self.repo.find_by_id(id) {
            item.tag = tag;
            return Some(item.clone());
        } else {
            println!("Item with id {} not found", id);
            return None;
        }
    }

    fn set_deadline(&mut self, id: u32, year: i32, month: u32, day: u32) -> Option<TodoItem> {
        let date = NaiveDate::from_ymd_opt(year, month, day)?;

        // 2. 转成当天开始的时间 00:00:00，再加上 Local 时区
        let deadline = Local
            .from_local_datetime(&date.and_hms_opt(0, 0, 0)?)
            .single()?;

        // 3. 用 repo 更新
        let item = self.repo.find_by_id(id)?;
        item.deadline = Some(deadline);

        Some(item.clone())
    }


}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::repo::InMemoryTodoRepo;
    use chrono::Local;

    #[test]
    fn test_create() {
        let repo = InMemoryTodoRepo::new();
        let mut service = TodoServiceImpl::new(repo);

        let item = service
            .create("task1", None, Tag::important_emergency, None)
            .unwrap();

        assert_eq!(item.id, 1);
        assert_eq!(item.title, "task1");
        assert_eq!(item.completed, false);
    }

    #[test]
    fn test_set_completed() {
        let repo = InMemoryTodoRepo::new();
        let mut service = TodoServiceImpl::new(repo);

        service.create("task1", None, Tag::None, None);
        let updated = service.set_completed(1, true).unwrap();

        assert_eq!(updated.completed, true);
    }

    #[test]
    fn test_delete() {
        let repo = InMemoryTodoRepo::new();
        let mut service = TodoServiceImpl::new(repo);

        service.create("task1", None, Tag::None, None);
        let deleted = service.delete(1).unwrap();

        assert_eq!(deleted.id, 1);
        assert!(service.delete(1).is_none());
    }

    #[test]
    fn test_change_tag() {
        let repo = InMemoryTodoRepo::new();
        let mut service = TodoServiceImpl::new(repo);

        service.create("task1", None, Tag::None, None);
        let item = service.change_tag(1, Tag::important_emergency).unwrap();

        assert!(matches!(item.tag, Tag::important_emergency));
    }

    #[test]
    fn test_set_deadline() {
        let repo = InMemoryTodoRepo::new();
        let mut service = TodoServiceImpl::new(repo);

        let deadline = Some(Local::now());
        service.create("task1", None, Tag::None, None);

        let item = service.set_deadline(1, 2025, 11,16).unwrap();
        assert!(item.deadline.is_some());
    }

    #[test]
    fn test_wrong_id(){
        let repo = InMemoryTodoRepo::new();
        let mut service = TodoServiceImpl::new(repo);

        assert!(service.delete(1).is_none());


    }
}


