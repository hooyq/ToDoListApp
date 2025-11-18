# TODO List 项目说明文档

## 1. 技术选型
- **编程语言**: Rust. 虽然我自己最常用的还是java,但是因为最近的工作和Rust比较相关，就想挑战一下，顺便磨练自己写rust代码的能力。 而且rust在运行效率和内存安全（尤其并发）上也有优势。
- **框架/库**：这里框架直接用最基础的三层框架，UI--service--repo. 每层之间通过接口交互。
- **数据库/存储**：用简单的json文件存储。方便，简单，快捷，移植性高。


## 2. 项目结构设计
- 整体架构说明（前端/后端/数据库关系，或命令行工具的模块划分）。
- 目录结构示例：
  ```
  src/
    data/
    model/
    repo/
    service/
    main.rs
  ```  
- data : 存储保存的json文件，可以在启动时加载
- model : 基本的数据结构 eg.ToDoItem
- repo : 数据库交互的接口
```rust
//repo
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
```
- service : 服务接口
```rust
//service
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
```
- main.rs : 程序入口
```
**注: Rust中的 ***trait*** 和java中的 ***interface*** 是一样的。定义好了trait可以有不同的实现。

不一样的是rust中没有class， 而是都用struct去实现，也没有继承，相当于把整个结构拉平，避免了java中复杂的继承关系。

```
### 设计思路
本次设计采用的是传统的三层分类 （UI/Service/Repo), 并且每个层级间通过接口交互。 通过这样的模式只要定义好了接口，后续实现可以多种多样。

Ex. 我们可以有InMemoryRepo 和 JsonRepo。 Service层在交互时并不用关心具体实现。 从而达到了清晰的分层结构，对项目后续扩展非常有帮助。


## 3. 需求细节与决策
### i. 实现功能
本次工作中把基本的要求都实现了

```
必须完成的功能
1. 添加待办事项（包含标题，描述可选）。
2. 删除待办事项。
3. 标记待办事项完成/未完成。
4. 查看待办事项列表。

基础扩展功能
1.数据持久化（json）。
2.任务分类（重要紧急/重要不紧急/不重要紧急/不重要不紧急/NONE）。
3.任务排序（截止日期）。
```

### ii. 结果演示
![img.png](img.png)

通过命令行演示 设计了不同的指令和对应参数。 如果想了解不同的指令参数，也可以直接输入该指令获得提示。


### iii. 实现细则

#### 输入不合法
```rust
// repo.rs::trait
  fn set_completed(&mut self, id: u32,bool : bool) -> Option<TodoItem>;
```
这里在定义接口时，使用了rust中的 ***Option*** 特性。 如果是合法输入(id找得到)，那就返回Item. 如果不合法(空输入，其他字符，找不到id) 返回None. 

____
#### 数据存储
这里选择了最简单的保存成json文件，通过序列化与反序列化获得我们的item。并且操作后自动保存。重新启动程序是会自动加载。

____
#### 排序逻辑
按照截止日期(None优先级最低)进行排序，但是为了避免重复写操作和更美观展示，排序操作只影响当前程序，重新启动后会按照id排序。
___

### iv. 拓展功能演示
这里以新增通知功能为例，展示本项目的高可扩展性

首先定义一个新的trait ***notifier*** 
```rust
pub trait Notifier {
    fn send_deadline_alert(&self, item: &TodoItem);
}
```

然后让我们的service 能够调用这个trait，并且在set_deadline时触发通知
```rust
//Service::set_deadline
let item = self.repo.set_deadline(id, deadline);

if let Some(item) = &item{
    self.notifier.send_deadline_alert(item);
}
```

这样我们在调用第三方库的接口时就会十分方便, 只需要去实现一个notifier,并且也可以有多种(email/手机通知等方式)
```rust
impl Notifier for DesktopNotifier {
    fn send_deadline_alert(&self, item: &TodoItem) {
        //第三方库调用here
        //接入想要调用的api
    }
}
```

当然目前对通知功能的实现只是在接口层面，具体实现需要考虑的因素还有很多（比如，更改deadline时 怎么确保取消旧的通知 / 提前多少天通知 等)

但是通过这样的框架 我们在扩展功能时能够确保原有功能的完整性，完成快速开发。

## 4. AI 使用说明
我自己目前在工作中还是会大量使用AI的。
我觉得对我最大的帮助是能够保持我思绪的连续性。我觉得AI就像是个随时在线的私人助手，无论什么问题，都能给你一定的思路当作参考，当然最后还是得自己判断。
就像在本次工作中，我从初期的项目设计，到中间具体实现和测试，还有最后的UI设计，都伴随AI参与。
往往是先有了一个想法，但是可能对可实现性，后续操作可能不太清晰，然后把问题扔给AI，根据提供的讯息自己判断有什么是有帮助的，然后尝试解决问题，然后发现新问题/想法，再不断轮回。通过AI，我可以保持着连续的思绪，从而快速的实现理想中的一些想法。

然后想谈谈自己对AI编程的看法。我觉得我们在使用AI来进行编程时，一个很重要的事情是，自己是否还掌控程序。
我自己之前在一些其他课堂项目中也尝试过直接让AI生成/重构代码。代价就是后续扩展和debug都苦难重重。
自此之后我在使用AI帮助我编程的一个重要前提，就是我必须保有这种掌控感。
这样就能极大利用AI带给我们的便利，又避免了过度使用，或者放弃思考追求快速成功的情况。

## 5. 运行与测试方式
### 本地运行方式（安装依赖、启动命令）

见README.md 开始运行。 

如果想要跑设计好的test case
```
cargo test
```

### 已测试过的环境

目前只在本地测试 （Windows 11)

### 已知问题与不足
1. UI 界面

目前的UI还是非常简陋，因为我自己确实前端技术栈不太熟练。后续想直接通过FFI调用， 然后直接把我的后端传给Android,然后用Android做一个app.

2. 数据存储

这里为了方便直接使用json文件存储，而且对存储的检查很少。实际肯定还是得加入数据库的模式。

## 6. 总结与反思
- 如果有更多时间，你会如何改进?
 
一开始想做的其实就是一个完整的Android app, 但是因为时间原因目前只用了CLI来展示。
- 你觉得这个实现的最大亮点是什么？  
我觉得最大的亮点就是框架清晰，分层明显，接口设计也较为完善。
后续无论是增加新的功能，或是真的去实现Android的前端，在这样的框架下都能快速扩展。
