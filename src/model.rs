use chrono::{DateTime, Local};
#[derive(Debug, Clone)]
pub struct TodoItem {
    pub id: u32,
    pub title: String,
    pub completed: bool,
    pub description : Option<String>,
    pub tag : Tag,
    pub deadline : Option<DateTime<Local>>,
}

impl TodoItem {
    pub fn new(id: u32, title: String, completed: bool, description: Option<String>, tag: Tag, deadline: Option<DateTime<Local>>) -> TodoItem {
        TodoItem{
            id : id,
            title:title,
            completed:completed,
            description:description,
            tag:tag,
            deadline: deadline,
        }
    }
}

#[derive(Debug, Clone)]
pub enum Tag {
    important_emergency,
    important_notemergency,
    notimportant_emergency,
    notimportant_notemergency,
    None
}

