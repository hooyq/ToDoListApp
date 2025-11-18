#![feature(proc_macro_hygiene, decl_macro)]

use crate::model::Tag;
use std::io;
use std::io::{BufRead, Write};


use std::path::PathBuf;




mod model;
mod repo;
mod service;
mod notifier;

use chrono::{Local, NaiveDate, TimeZone};
use crate::notifier::DesktopNotifier;
use crate::repo::json_repo::JsonTodoRepo;
use crate::service::{TodoService, TodoServiceImpl};

// 表单结构体：匹配HTML
fn main() {
    println!("=== Rust ToDo CLI App ===");
    let file_path = std::path::PathBuf::from("./src/data/todos.json");
    let repo = JsonTodoRepo::load(file_path);
    let notifier = DesktopNotifier;
    let mut service = TodoServiceImpl::new(repo,notifier);

    // 启动时自动显示列表（如果有数据）
    list_todos(&service);

    loop {
        println!("\nCommands: sort, add, desc <id> <description>, complete <id>, delete <id>, tag <id> <tag>, deadline <id> <date>, quit");
        print!("Enter command: ");
        io::stdout().flush().unwrap();

        let stdin = io::stdin();
        let mut line = String::new();
        stdin.lock().read_line(&mut line).unwrap();
        let input = line.trim().to_lowercase();

        if input == "quit" || input == "exit" {
            println!("Goodbye!");
            break;
        }

        let mut printed = false;  // 标志：是否成功处理（用于自动打印列表）

        match input.as_str() {
            "list" => {
                list_todos(&service);
                printed = true;
            }
            cmd if cmd.starts_with("add") => {
                if add_todo(&mut service, &input[3..].trim()) {
                    printed = true;
                }
            }
            cmd if cmd.starts_with("desc") => {
                if set_description(&mut service, &input[4..].trim()) {
                    printed = true;
                }
            }
            cmd if cmd.starts_with("complete") => {
                if complete_todo(&mut service, parse_id(&cmd[8..].trim())) {
                    printed = true;
                }
            }
            cmd if cmd.starts_with("delete") => {
                if delete_todo(&mut service, parse_id(&cmd[6..].trim())) {
                    printed = true;
                }
            }
            cmd if cmd.starts_with("tag") => {
                if set_tag(&mut service, &input[3..].trim()) {
                    printed = true;
                }
            }
            cmd if cmd.starts_with("deadline") => {
                if set_deadline(&mut service, &input[8..].trim()) {
                    printed = true;
                }
            }

            cmd if cmd.starts_with("sort") => {
                service.sort();
                printed = true;

            }
            _ => println!("Unknown command. Try 'add <title>'"),
        }

        // 成功处理后自动打印更新列表
        if printed {
            list_todos(&service);
        }
    }
}

// list_todos：保持之前的块区域表格（从上个响应复制）
fn list_todos(service: &impl TodoService) {
    let todos = service.list();
    if todos.is_empty() {
        println!("\n📝 No todos yet. Add one with 'add <title>'!");
        return;
    }

    // 表格配置：固定列宽
    let col_widths = [
        4,   // ID
        4,   // Status
        30,  // Title
        25,  // Desc
        25,  // Tag
        12,  // Deadline
        10,  // Completed
    ];
    let total_width = col_widths.iter().sum::<usize>() + col_widths.len() * 3 - 3;

    // 顶部边框
    println!("\n┌{0:─<width$}┐", "", width=total_width);
    // 标题行
    let header = format!(
        "│ {:<id$} │ {:<status$} │ {:<title$} │ {:<desc$} │ {:<tag$} │ {:<dl$} │ {:<comp$} │",
        "ID", "[STATUS]", "TITLE", "DESCRIPTION", "TAG", "DEADLINE", "COMPLETED",
        id=col_widths[0], status=col_widths[1], title=col_widths[2], desc=col_widths[3],
        tag=col_widths[4], dl=col_widths[5], comp=col_widths[6]
    );
    println!("{header}");
    // 分隔线
    println!("├{0:─<width$}┤", "", width=total_width);

    // 数据行
    for item in todos {
        let status = if item.completed { "[X]" } else { "[ ]" };
        let description = item.description.as_ref().map_or("None", |d| &d[..std::cmp::min(d.len(), col_widths[3])]);
        let title = item.title[..std::cmp::min(item.title.len(), col_widths[2])].to_string();
        let tag_str = format!("{:?}", item.tag);
        let deadline = item.deadline.map_or_else(
            || "-".to_string(),
            |d| d.format("%Y-%m-%d").to_string()
        );
        let completed_str = if item.completed { "Yes" } else { "No" };

        let row = format!(
            "│ {:<id$} │ {:<status$} │ {:<title$} │ {:<desc$} │ {:<tag$} │ {:<dl$} │ {:<comp$} │",
            item.id.to_string(),  // 转为 str
            status,
            title,
            description,
            &tag_str[..std::cmp::min(tag_str.len(), col_widths[4])],
            deadline,
            completed_str,
            id=col_widths[0], status=col_widths[1], title=col_widths[2], desc=col_widths[3],
            tag=col_widths[4], dl=col_widths[5], comp=col_widths[6]
        );
        println!("{row}");
    }


}

// 更新其他函数：返回 bool（成功与否，用于自动打印）
fn add_todo(service: &mut impl TodoService, rest: &str) -> bool {
    if rest.is_empty() {
        println!("Usage: add <title> (e.g., add Buy milk)");
        return false;
    }
    let tag = Tag::None;
    if service.create(rest, None, tag, None).is_some() {
        println!("Added Todo with ID: {}", service.list().last().unwrap().id);  // 显示新 ID
        true
    } else {
        println!("Failed to add.");
        false
    }
}

fn complete_todo(service: &mut impl TodoService, id: Option<u32>) -> bool {
    if let Some(id) = id {
        let item = service.set_completed(id, true);
        if let Some(item) = item {
            println!("Marked ID {} as completed.", id);
            true
        } else {
            println!("Todo ID {} not found.", id);
            false
        }
    } else {
        println!("Usage: complete <id> (e.g., complete 1)");
        false
    }
}

fn delete_todo(service: &mut impl TodoService, id: Option<u32>) -> bool {
    if let Some(id) = id {
        let item = service.delete(id);
        if let Some(item) = item {
            println!("Deleted ID {}.", id);
            true
        } else {
            println!("Todo ID {} not found.", id);
            false
        }
    } else {
        println!("Usage: delete <id> (e.g., delete 1)");
        false
    }
}

fn set_tag(service: &mut impl TodoService, rest: &str) -> bool {
    let parts: Vec<&str> = rest.split_whitespace().collect();
    if parts.len() < 2{
        println!("Usage: tag <id> <tag> (tags: ie, in, ne, nn)");
        println!("ie=ImportantEmergency, in=ImportantNotEmergency, ne=NotImportantEmergency, nn=NotImportantNotEmergency");
        return false;
    }
    let id = parts[0].parse::<u32>().ok();
    let tag_str = parts[1];
    let tag = match tag_str {
        "ie" => Tag::important_emergency,
        "in" => Tag::important_notemergency,
        "ne" => Tag::notimportant_emergency,
        "nn"  => Tag::notimportant_notemergency,
        _ => Tag::None

    };
    if let Some(id) = id {
        let item = service.set_tag(id, tag);
        if let Some(item) = item {
            println!("Set tag for ID {} to {:?}.", id, item.tag);
            true
        } else {
            println!("ID {} not found.", id);
            false
        }
    } else {
        println!("Invalid ID.");
        false
    }
}

fn set_deadline(service: &mut impl TodoService, rest: &str) -> bool {
    let parts: Vec<&str> = rest.split_whitespace().collect();
    if parts.len() < 4 {
        println!("Usage: deadline <id> <year> <month> <day> (e.g., deadline 1 2025 11 18)");
        return false;
    }
    let id_str = parts[0];
    let id = id_str.parse::<u32>().ok();
    let year_str = parts[1];
    let month_str = parts[2];
    let day_str = parts[3];
    if let (Some(id), Ok(year), Ok(month), Ok(day)) = (
        id,
        year_str.parse::<i32>(),
        month_str.parse::<u32>(),
        day_str.parse::<u32>()
    ) {
        // 调用新签名
        let item = service.set_deadline(id, year, month, day);
        if let Some(item) = item {
            println!("Set deadline for ID {} to {}-{}-{:02}.", id, year, month, day);
            true
        } else {
            println!("ID {} not found or invalid date (e.g., month 1-12, day 1-31).", id);
            false
        }
    } else {
        println!("Invalid input: ID/year/month/day must be integers (e.g., 1 2025 11 18).");
        false
    }
}

fn set_description(service: &mut impl TodoService, rest: &str) -> bool {
    let parts: Vec<&str> = rest.split_whitespace().collect();  // e.g., ["1", "Buy", "some", "milk"]
    if parts.is_empty() {
        println!("Usage: describe <id> <description> (e.g., describe 1 Buy some milk tomorrow)");
        println!("Note: Description can have spaces;");
        return false;
    }
    // 解析 id：取第一个 part
    let id = parts[0].parse::<u32>().ok();  // 直接 parts[0]，因为 len() >=1
    if let Some(id) = id {
        // 解析 desc：剩余 parts join(" ")（支持多词）
        let desc = if parts.len() > 1 {
            parts[1..].join(" ")  // e.g., "Buy some milk"
        } else {
            String::new()  // 空描述
        };
        if !desc.is_empty() {
            let item = service.set_description(id, &desc);
            if let Some(item) = item {  // &desc: &str
                println!("Set description for ID {} to '{}'.", id, desc);
                true
            } else {
                println!("ID {} not found.", id);
                false
            }
        } else {
            println!("Description cannot be empty (provide text after ID).");
            false
        }
    } else {
        println!("Invalid ID: '{}'. Must be a number.", parts[0]);
        false
    }
}
fn parse_id(s: &str) -> Option<u32> {
    s.trim().parse::<u32>().ok()
}