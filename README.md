### To Do List App
```
git clone https://github.com/hooyq/ToDoListApp.git
cd ToDoListApp

cargo run  //开始运行
```

#### 然后就可以根据terminal上列出的功能进行操作
```
=== Rust ToDo CLI App ===

┌────────────────────────────────────────────────────────────────────────────────────────────────────────────────────────────────┐
│ ID   │ [STATUS] │ TITLE                          │ DESCRIPTION               │ TAG                       │ DEADLINE     │ COMPLETED  │
├────────────────────────────────────────────────────────────────────────────────────────────────────────────────────────────────┤
│ 1    │ [X]  │ hello                          │ happy everyday            │ important_emergency       │ 2025-11-18   │ Yes        │
│ 2    │ [ ]  │ hi                             │ None                      │ None                      │ 2025-01-01   │ No         │
│ 3    │ [ ]  │ happy                          │ None                      │ None                      │ -            │ No         │

Commands: sort, add, desc <id> <description>, complete <id>, delete <id>, tag <id> <tag>, deadline <id> <date>, quit
Enter command: quit
Goodbye!

```

#### 对于不同命令的参数可以直接输入该命令查看
```
=== Rust ToDo CLI App ===

┌────────────────────────────────────────────────────────────────────────────────────────────────────────────────────────────────┐
│ ID   │ [STATUS] │ TITLE                          │ DESCRIPTION               │ TAG                       │ DEADLINE     │ COMPLETED  │
├────────────────────────────────────────────────────────────────────────────────────────────────────────────────────────────────┤
│ 1    │ [X]  │ hello                          │ happy everyday            │ important_emergency       │ 2025-11-18   │ Yes        │
│ 2    │ [ ]  │ hi                             │ None                      │ None                      │ 2025-01-01   │ No         │
│ 3    │ [ ]  │ happy                          │ None                      │ None                      │ -            │ No         │

Commands: sort, add, desc <id> <description>, complete <id>, delete <id>, tag <id> <tag>, deadline <id> <date>, quit
Enter command: add 
Usage: add <title> (e.g., add Buy milk)

Commands: sort, add, desc <id> <description>, complete <id>, delete <id>, tag <id> <tag>, deadline <id> <date>, quit
Enter command: desc
Usage: describe <id> <description> (e.g., describe 1 Buy some milk tomorrow)
Note: Description can have spaces;

Commands: sort, add, desc <id> <description>, complete <id>, delete <id>, tag <id> <tag>, deadline <id> <date>, quit
Enter command: 
```

