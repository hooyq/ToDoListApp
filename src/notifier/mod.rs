use crate::model::TodoItem;

pub trait Notifier {
    fn send_deadline_alert(&self, item: &TodoItem);
}


pub struct DesktopNotifier;


impl Notifier for DesktopNotifier {
    fn send_deadline_alert(&self, item: &TodoItem) {
        //第三方库调用here
        //接入想要调用的api
    }
}