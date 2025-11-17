#![feature(proc_macro_hygiene, decl_macro)]

use std::io;
use std::io::Write;
use std::sync::{Arc, Mutex};
use crate::json_repo::JsonTodoRepo;
use crate::model::Tag;
use crate::service::{TodoService, TodoServiceImpl};



#[macro_use] extern crate rocket;
#[macro_use] extern crate rocket_dyn_templates;

mod model;
mod repo;
mod service;
mod json_repo;

use rocket::{fairing::AdHoc, get, launch, post, routes, State, form::FromForm};
use rocket::response::Redirect;
use rocket_dyn_templates::{Template, context};
use std::path::{Path, PathBuf};

use std::collections::HashMap;
use chrono::{Local, NaiveDate, TimeZone};
use rocket::form::Form;

// 表单结构体：匹配HTML
#[derive(FromForm, Debug)]
struct CreateForm {
    title: String,
    description: Option<String>,
    tag: String,
    deadline: Option<String>,  // YYYY-MM-DD
}

// App状态：Service共享
#[derive(Clone)]
struct AppState {
    service: Arc<Mutex<Box<dyn TodoService + Send + Sync>>>,  // Box<dyn> 泛型到trait object（并发）
}

#[launch]
fn rocket() -> _ {
    // 初始化Repo和Service
    let json_path = PathBuf::from("./todos.json");  // 项目根
    let repo = JsonTodoRepo::load(json_path);
    let service: Box<dyn TodoService + Send + Sync> = Box::new(TodoServiceImpl::new(repo));
    let state = AppState {
        service: Arc::new(Mutex::new(service)),
    };

    rocket::build()
        .attach(Template::fairing())
        .manage(state)
        .mount("/", routes![list, create, complete, delete])
}

#[get("/")]
fn list(state: &State<AppState>) -> Template {
    let service = state.service.lock().unwrap();
    let todos = service.list();
    let mut ctx: HashMap<String, String> = HashMap::new();  // Tera context
    ctx.insert("todos".to_string(), serde_json::to_string(&todos).unwrap());  // 等下，Tera直接用Vec<TodoItem>？ 需custom
    // 标准：Tera支持struct，但为简单，用context!
    Template::render("list", context! { todos: todos })
}

#[post("/create")]
fn create(form: Form<CreateForm>, state: &State<AppState>) -> Redirect {
    let mut service = state.service.lock().unwrap();

    // 解析 tag：匹配 HTML select value（不变）
    let tag = match form.tag.as_str() {
        "important_emergency" => Tag::important_emergency,
        "important_not_emergency" => Tag::important_notemergency,
        "not_important_emergency" => Tag::notimportant_emergency,
        "not_important_not_emergency" => Tag::notimportant_notemergency,
        _ => Tag::None,
    };

    // 修复：解析 deadline 从 "YYYY-MM-DD" 到 Option<DateTime<Local>>
    let deadline = form.deadline.as_ref().and_then(|s| {
        // 步骤1: 解析 NaiveDate
        let date = NaiveDate::parse_from_str(s, "%Y-%m-%d").ok()?;

        // 步骤2: 添加时间 00:00:00 -> NaiveDateTime（午夜）
        let naive_dt = date.and_hms_opt(0, 0, 0)?;

        // 步骤3: 转为 Local DateTime（用系统时区）
        // 无需 &Local 参数！Local 是 TimeZone impl
        Local::from_local_datetime(&naive_dt).single()  // OffsetResult -> Option<DateTime<Local>>
    });

    // 创建 Todo（不变）
    service.create(&form.title, form.description.clone(), tag, deadline);

    Redirect::to(uri!(list))
}

#[get("/complete/<id>")]
fn complete(id: u32, state: &State<AppState>) -> Redirect {
    let mut service = state.service.lock().unwrap();
    service.set_completed(id, true);
    Redirect::to(uri!(list))
}

#[get("/delete/<id>")]
fn delete(id: u32, state: &State<AppState>) -> Redirect {
    let mut service = state.service.lock().unwrap();
    let _ = service.delete(id);
    Redirect::to(uri!(list))
}