use std::fs::File;
use std::io::{Read, Write};
use std::path::PathBuf;
use chrono::{DateTime, Local};
use crate::model::{Tag, TodoItem};
use crate::repo::TodoRepository;

//json 存储
#[derive(Debug)]
pub struct JsonTodoRepo {
    path: PathBuf,
    items: Vec<TodoItem>,
}

impl JsonTodoRepo {
    pub fn load(path: impl Into<PathBuf>) -> Self {
        let path = path.into();

        // 1. 如果文件不存在，初始化空 Vec
        let items = if path.exists() {
            let mut file = File::open(&path).expect("Cannot open Todo JSON");
            let mut contents = String::new();
            file.read_to_string(&mut contents).unwrap();

            serde_json::from_str(&contents).unwrap_or_else(|_| Vec::new())
        } else {
            Vec::new()
        };

        Self { path, items }
    }

    fn save(&self) {
        let json = serde_json::to_string_pretty(&self.items)
            .expect("Failed to serialize JSON");

        let mut file = File::create(&self.path)
            .expect("Cannot write JSON file");
        file.write_all(json.as_bytes()).unwrap();
    }
}

impl TodoRepository for JsonTodoRepo {
    fn add(&mut self, item: TodoItem) {
        self.items.push(item);
        self.save()
    }

    fn list(&self) -> Vec<TodoItem> {
        self.items.clone()
    }

    fn set_completed(&mut self, id: u32, bool: bool)-> Option<TodoItem> {
        let mut updated_item = None;
        if let Some(item) = self.find_by_id(id){
            item.completed = bool;
            updated_item = Some(item.clone());
        }
        self.save();
        updated_item

    }

    fn remove(&mut self, id: u32) -> Option<TodoItem> {
        let mut removed_item = None;
        if let Some(item) = self.find_by_id(id){
            removed_item = Some(item.clone());
            self.items.retain(|t| t.id != id);
        }
        self.save();
        return removed_item;
    }

    fn find_by_id(&mut self, id: u32) -> Option<&mut TodoItem> {
        self.items.iter_mut().find(|item| item.id == id)
    }

    fn set_deadline(&mut self, id: u32, deadline: DateTime<Local>) -> Option<TodoItem> {
        let mut updated_item = None;
        if let Some(item) = self.find_by_id(id){
            item.deadline = Some(deadline);
            updated_item = Some(item.clone());
        }
        self.save();
        return updated_item;
    }

    fn set_description(&mut self, id: u32, description: String)-> Option<TodoItem> {
        let mut updated_item = None;
        if let Some(item) = self.find_by_id(id){
            item.description = Some(description);
            updated_item = Some(item.clone());
        }

        self.save();
        return updated_item;
    }

    fn set_tag(&mut self, id: u32, tag: Tag)-> Option<TodoItem> {
        let mut updated_item = None;
        if let Some(item) = self.find_by_id(id){
            item.tag = tag;
            updated_item = Some(item.clone());
        }
        self.save();
        return updated_item;
    }

    fn set_title(&mut self, id: u32, title: String) -> Option<TodoItem> {
        let mut updated_item = None;
        if let Some(item) = self.find_by_id(id){
            item.title = title;
            updated_item = Some(item.clone());
        }
        self.save();
        return updated_item;
    }

    fn sort(&mut self) {
        self.items.sort_by(|a, b| {
            // 自定义 cmp：None > Some；如果两者都 None/Some，则比较值
            match (a.deadline.is_none(), b.deadline.is_none()) {
                (true, false) => std::cmp::Ordering::Greater,   // a None, b Some → a 后
                (false, true) => std::cmp::Ordering::Less,      // a Some, b None → a 前
                (true, true) => std::cmp::Ordering::Equal,      // 两者 None → 相等
                (false, false) => a.deadline.cmp(&b.deadline),  // 两者 Some → 正常 cmp
            }
        });
    }
}


#[cfg(test)]
mod tests {
    use super::*;
    use std::fs::{self, File};
    use std::io::Read;
    use chrono::{DateTime, Local, TimeZone};
    use crate::model::{Tag, TodoItem};  // 假设你的 TodoItem 和 Tag 在 crate::model 中定义
    use tempfile::{tempdir, TempDir};  // 需要在 Cargo.toml [dev-dependencies] 添加: tempfile = "3.0"

    // 辅助函数：创建测试 TodoItem（假设 TodoItem 字段：id: u32, title: String, description: Option<String>, completed: bool, deadline: Option<DateTime<Local>>, tag: Option<Tag>）
    fn create_test_item(id: u32, title: &str) -> TodoItem {
        TodoItem {
            id,
            title: title.to_string(),
            description: None,
            completed: false,
            deadline: None,
            tag: Tag :: None,
        }
    }

    // 辅助函数：从文件读取并反序列化为 Vec<TodoItem>
    fn read_items_from_file(path: &str) -> Vec<TodoItem> {
        if !std::path::Path::new(path).exists() {
            return vec![];
        }
        let mut file = File::open(path).expect("Cannot open test file");
        let mut contents = String::new();
        file.read_to_string(&mut contents).expect("Failed to read file");
        serde_json::from_str(&contents).unwrap_or_else(|_| vec![])
    }

    #[test]
    fn test_load_not_exists() {
        let temp_dir = tempdir().expect("Failed to create temp dir");
        let file_path = temp_dir.path().join("todos.json");

        let repo = JsonTodoRepo::load(&file_path);
        assert_eq!(repo.items.len(), 0);
        assert_eq!(repo.path, file_path);
    }

    #[test]
    fn test_load_exists_empty() {
        let temp_dir = tempdir().expect("Failed to create temp dir");
        let file_path = temp_dir.path().join("todos.json");
        // 创建空文件
        File::create(&file_path).expect("Failed to create empty file");

        let repo = JsonTodoRepo::load(&file_path);
        assert_eq!(repo.items.len(), 0);
    }

    #[test]
    fn test_load_exists_with_data() {
        let temp_dir = tempdir().expect("Failed to create temp dir");
        let file_path = temp_dir.path().join("todos.json");

        // 预写一些 JSON 数据（假设 TodoItem 序列化格式）
        let test_items = vec![
            create_test_item(1, "Task 1"),
            create_test_item(2, "Task 2"),
        ];
        let json = serde_json::to_string_pretty(&test_items).expect("Failed to serialize");
        fs::write(&file_path, json).expect("Failed to write test data");

        let repo = JsonTodoRepo::load(&file_path);
        assert_eq!(repo.items.len(), 2);
        assert_eq!(repo.items[0].id, 1);
        assert_eq!(repo.items[0].title, "Task 1");
        assert_eq!(repo.items[1].id, 2);
        assert_eq!(repo.items[1].title, "Task 2");
    }

    #[test]
    fn test_add_and_list() {
        let temp_dir = tempdir().expect("Failed to create temp dir");
        let file_path = temp_dir.path().join("todos.json");
        let mut repo = JsonTodoRepo::load(&file_path);

        let item1 = create_test_item(1, "New Task");
        let item2 = create_test_item(2, "Another Task");

        repo.add(item1.clone());
        repo.add(item2.clone());

        let listed = repo.list();
        assert_eq!(listed.len(), 2);
        assert_eq!(listed[0], item1);
        assert_eq!(listed[1], item2);

        // 验证保存到文件
        let saved_items = read_items_from_file(file_path.to_str().unwrap());
        assert_eq!(saved_items.len(), 2);
        assert_eq!(saved_items[0], item1);
        assert_eq!(saved_items[1], item2);
    }

    #[test]
    fn test_set_completed() {
        let temp_dir = tempdir().expect("Failed to create temp dir");
        let file_path = temp_dir.path().join("todos.json");
        let mut repo = JsonTodoRepo::load(&file_path);

        let item = create_test_item(1, "Test Task");
        repo.add(item.clone());

        // 设置为 true
        let updated = repo.set_completed(1, true);
        assert!(updated.is_some());
        let update = updated.unwrap();
        assert_eq!(update.id, 1);
        assert!(update.completed);

        // 验证内存
        let listed = repo.list();
        assert!(listed[0].completed);

        // 验证文件保存
        let saved_items = read_items_from_file(file_path.to_str().unwrap());
        assert_eq!(saved_items.len(), 1);
        assert!(saved_items[0].completed);
    }

    #[test]
    fn test_set_completed_not_found() {
        let temp_dir = tempdir().expect("Failed to create temp dir");
        let file_path = temp_dir.path().join("todos.json");
        let mut repo = JsonTodoRepo::load(&file_path);

        let updated = repo.set_completed(999, false);
        assert!(updated.is_none());

        // 文件仍为空
        let saved_items = read_items_from_file(file_path.to_str().unwrap());
        assert_eq!(saved_items.len(), 0);
    }

    #[test]
    fn test_remove() {
        let temp_dir = tempdir().expect("Failed to create temp dir");
        let file_path = temp_dir.path().join("todos.json");
        let mut repo = JsonTodoRepo::load(&file_path);

        let item1 = create_test_item(1, "To Remove");
        let item2 = create_test_item(2, "Keep");
        repo.add(item1.clone());
        repo.add(item2.clone());

        // 移除 ID 1
        let removed = repo.remove(1);
        assert!(removed.is_some());
        assert_eq!(removed.unwrap(), item1);

        let listed = repo.list();
        assert_eq!(listed.len(), 1);
        assert_eq!(listed[0], item2);

        // 验证文件
        let saved_items = read_items_from_file(file_path.to_str().unwrap());
        assert_eq!(saved_items.len(), 1);
        assert_eq!(saved_items[0], item2);
    }

    #[test]
    fn test_remove_not_found() {
        let temp_dir = tempdir().expect("Failed to create temp dir");
        let file_path = temp_dir.path().join("todos.json");
        let mut repo = JsonTodoRepo::load(&file_path);

        let removed = repo.remove(999);
        assert!(removed.is_none());

        let listed = repo.list();
        assert_eq!(listed.len(), 0);
    }

    #[test]
    fn test_find_by_id() {
        let temp_dir = tempdir().expect("Failed to create temp dir");
        let file_path = temp_dir.path().join("todos.json");
        let mut repo = JsonTodoRepo::load(&file_path);

        let item = create_test_item(1, "Find Me");
        repo.add(item.clone());

        // 找到
        if let Some(found) = repo.find_by_id(1) {
            assert_eq!(found.id, 1);
            assert_eq!(found.title, "Find Me");
            // 修改以测试可变引用
            found.completed = true;
        } else {
            panic!("Not found");
        }

        // 验证变化
        let listed = repo.list();
        assert!(listed[0].completed);

        // 未找到
        assert!(repo.find_by_id(999).is_none());
    }

    #[test]
    fn test_set_deadline() {
        let temp_dir = tempdir().expect("Failed to create temp dir");
        let file_path = temp_dir.path().join("todos.json");
        let mut repo = JsonTodoRepo::load(&file_path);

        let item = create_test_item(1, "Deadline Task");
        repo.add(item.clone());

        let now = Local::now();  // 当前本地时间
        let updated = repo.set_deadline(1, now);
        assert!(updated.is_some());
        let update = updated.unwrap();
        assert_eq!(update.id, 1);
        assert_eq!(update.deadline, Some(now));

        // 验证文件
        let saved_items = read_items_from_file(file_path.to_str().unwrap());
        assert_eq!(saved_items.len(), 1);
        assert_eq!(saved_items[0].deadline, Some(now));
    }

    #[test]
    fn test_set_description() {
        let temp_dir = tempdir().expect("Failed to create temp dir");
        let file_path = temp_dir.path().join("todos.json");
        let mut repo = JsonTodoRepo::load(&file_path);

        let item = create_test_item(1, "Desc Task");
        repo.add(item.clone());

        let updated = repo.set_description(1, "New Description".to_string());
        assert!(updated.is_some());
        let updated = updated.unwrap();
        assert_eq!(updated.id, 1);
        assert_eq!(updated.description, Some("New Description".to_string()));

        // 验证文件
        let saved_items = read_items_from_file(file_path.to_str().unwrap());
        assert_eq!(saved_items[0].description, Some("New Description".to_string()));
    }

    #[test]
    fn test_set_tag() {
        let temp_dir = tempdir().expect("Failed to create temp dir");
        let file_path = temp_dir.path().join("todos.json");
        let mut repo = JsonTodoRepo::load(&file_path);

        let item = create_test_item(1, "Tag Task");
        repo.add(item.clone());

        let test_tag = Tag::important_emergency;
        let updated = repo.set_tag(1, test_tag.clone());
        assert!(updated.is_some());
        let updated = updated.unwrap();
        assert_eq!(updated.id, 1);
        assert_eq!(updated.tag, test_tag);

        // 验证文件
        let saved_items = read_items_from_file(file_path.to_str().unwrap());
        assert_eq!(saved_items[0].tag, test_tag);
    }

    #[test]
    fn test_set_title() {
        let temp_dir = tempdir().expect("Failed to create temp dir");
        let file_path = temp_dir.path().join("todos.json");
        let mut repo = JsonTodoRepo::load(&file_path);

        let item = create_test_item(1, "Old Title");
        repo.add(item.clone());

        let updated = repo.set_title(1, "New Title".to_string());
        assert!(updated.is_some());
        let updated = updated.unwrap();
        assert_eq!(updated.id, 1);
        assert_eq!(updated.title, "New Title");

        // 验证文件
        let saved_items = read_items_from_file(file_path.to_str().unwrap());
        assert_eq!(saved_items[0].title, "New Title");
    }

    #[test]
    fn test_integration_add_update_remove_and_persist() {
        let temp_dir = tempdir().expect("Failed to create temp dir");
        let file_path = temp_dir.path().join("todos.json");
        let mut repo = JsonTodoRepo::load(&file_path);

        // Add
        let item1 = create_test_item(1, "Item1");
        let item2 = create_test_item(2, "Item2");
        repo.add(item1.clone());
        repo.add(item2.clone());

        // Update
        repo.set_completed(1, true);
        repo.set_title(2, "Updated Item2".to_string());

        // Remove
        let _removed = repo.remove(2);

        // List 验证
        let listed = repo.list();
        assert_eq!(listed.len(), 1);
        assert_eq!(listed[0].id, 1);
        assert!(listed[0].completed);
        assert_eq!(listed[0].title, "Item1");

        // 验证完整持久化（重载验证）
        let reloaded_repo = JsonTodoRepo::load(&file_path);
        let reloaded_list = reloaded_repo.list();
        assert_eq!(reloaded_list.len(), 1);
        assert_eq!(reloaded_list[0], listed[0]);  // 匹配
    }
}
