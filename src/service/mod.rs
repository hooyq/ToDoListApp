// src/service.rs

use std::ops::Not;
use chrono::{DateTime, Local, NaiveDate, TimeZone};
use crate::model::{Tag, TodoItem};
use crate::notifier::Notifier;
use crate::repo::TodoRepository;

pub trait TodoService {
    fn create(&mut self, title: &str, description: Option<String>, tag : Tag,deadline: Option<DateTime<Local>>) -> Option<TodoItem>;
    fn list(&self) -> Vec<TodoItem>;
    fn set_completed(&mut self, id: u32,bool : bool) -> Option<TodoItem>;

    fn delete(&mut self, id: u32)-> Option<TodoItem>;

    fn set_tag(&mut self, id: u32, tag : Tag) -> Option<TodoItem>;

    fn set_deadline(&mut self, id: u32, year: i32, month: u32, day: u32) -> Option<TodoItem>;

    fn set_description(&mut self, id: u32, description: &String) -> Option<TodoItem>;
    fn set_title(&mut self, id: u32, title: String) -> Option<TodoItem>;

    fn sort(&mut self);

}

pub struct TodoServiceImpl<R: TodoRepository, N:Notifier> {
    repo: R,
    notifier :N,
    next_id: u32,
}

impl<R: TodoRepository, N:Notifier> TodoServiceImpl<R, N> {
    pub fn new(repo: R, notifier : N) -> Self {
        // 从 repo 计算初始 next_id（持久化通过 todos）
        let todos = repo.list();
        let max_id = todos.iter().map(|t| t.id).max().unwrap_or(0);
        let next_id = max_id + 1;
        Self {repo:repo, notifier:notifier, next_id: next_id}
    }
}

impl<R: TodoRepository, N:Notifier> TodoService for TodoServiceImpl<R, N> {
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
        self.repo.set_completed(id, bool)
    }

    fn delete(&mut self, id: u32) -> Option<TodoItem> {
        self.repo.remove(id)
    }

    fn set_tag(&mut self, id: u32, tag: Tag) -> Option<TodoItem> {
    self.repo.set_tag(id, tag)
    }

    fn set_deadline(&mut self, id: u32, year: i32, month: u32, day: u32) -> Option<TodoItem> {
        let date = NaiveDate::from_ymd_opt(year, month, day)?;

        // 2. 转成当天开始的时间 00:00:00，再加上 Local 时区
        let deadline = Local
            .from_local_datetime(&date.and_hms_opt(0, 0, 0)?)
            .single()?;


        let item = self.repo.set_deadline(id, deadline);

        if let Some(item) = &item{
            self.notifier.send_deadline_alert(item);
        }
        return item;





    }

    fn set_description(&mut self, id: u32, description: &String) -> Option<TodoItem> {
        self.repo.set_description(id, String::from(description))
    }

    fn set_title(&mut self, id: u32, title: String) -> Option<TodoItem> {
    self.repo.set_title(id, title)
    }

    fn sort(&mut self) {
        self.repo.sort();
    }
}




