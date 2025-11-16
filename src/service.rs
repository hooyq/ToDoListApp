// // src/service.rs
// 
// use crate::model::TodoItem;
// use crate::repo::TodoRepository;
// 
// pub trait TodoService {
//     fn create(&mut self, title: &str, description: Option<String>);
//     fn list(&self) -> Vec<TodoItem>;
//     fn complete_todo(&mut self, id: u32) -> bool;
//     
//     fn delete
// }
// 
// pub struct TodoServiceImpl<R: TodoRepository> {
//     repo: R,
//     next_id: u32,
// }
// 
// impl<R: TodoRepository> TodoServiceImpl<R> {
//     pub fn new(repo: R) -> Self {
//         Self { repo, next_id: 1 }
//     }
// }
// 
// impl<R: TodoRepository> TodoService for TodoServiceImpl<R> {
//     fn create_todo(&mut self, title: &str, description: Option<String>) {
//         let item = TodoItem {
//             id: self.next_id,
//             title: title.to_string(),
//             completed: false,
//             description: description,
//         };
//         self.repo.add(item);
//         self.next_id += 1;
//     }
// 
//     fn list_todos(&self) -> Vec<TodoItem> {
//         self.repo.list()
//     }
// 
//     fn complete_todo(&mut self, id: u32) -> bool {
//         self.repo.mark_done(id)
//     }
// }
