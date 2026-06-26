use crate::{errors::ApplicationError, ui::create_element};
use arrayvec::ArrayString;
use snafu::ResultExt;
use wasm_bindgen::{JsCast, prelude::Closure};

pub enum Sender {
    Me,
    Other,
    System,
}

pub struct ChatEntry<'a> {
    pub sender: Sender,
    pub owner: u32,
    pub content: &'a str,
    pub ui_elements: [web_sys::Element; 3],
    // pub timestamp: &'a str,
}
impl<'a> ChatEntry<'a> {
    pub fn new(
        sender: Sender,
        owner: u32,
        content: &'a str,
        body: &web_sys::Element,
    ) -> Result<Self, ApplicationError> {
        let sender_class = match sender {
            Sender::Me => "my-chat-message",
            Sender::Other => "other-chat-message",
            Sender::System => "system-chat-message",
        };
        
        let ui = create_element(
            super::ElementTagType::Div,
            None,
            Some(sender_class),
            body,
            None,
        )?;

        let timestamp = get_timestamp();

        use std::fmt::Write;
        let mut owner_s = arrayvec::ArrayString::<64>::new();
        write!(owner_s, "{}", owner).unwrap();

        let callback = Closure::wrap(Box::new(
            move |entries: js_sys::Array, observer: web_sys::IntersectionObserver| {
                for entry in entries.iter() {
                    let entry: web_sys::IntersectionObserverEntry = entry.unchecked_into();
                    if entry.is_intersecting() {
                        let target = entry.target();
                        target.class_list().add_1("visible").unwrap();
                        observer.unobserve(&target);
                    }
                }
            },
        )
            as Box<dyn Fn(js_sys::Array, web_sys::IntersectionObserver)>);

        let observer =
            web_sys::IntersectionObserver::new(callback.as_ref().unchecked_ref()).unwrap();

        observer.observe(&ui);
        callback.forget();

        let mut chat_author = arrayvec::ArrayString::<256>::new();
        chat_author.push_str(owner_s.as_str());
        chat_author.push_str(" - ");
        chat_author.push_str(timestamp.as_str());

        Ok(Self {
            sender,
            owner,
            content,
            ui_elements: [
                create_element(
                    super::ElementTagType::Div,
                    None,
                    Some("chat-content"),
                    &ui,
                    Some(content),
                )?,
                create_element(
                    super::ElementTagType::Div,
                    None,
                    Some("chat-author"),
                    &ui,
                    Some(chat_author.as_str()),
                )?,
                ui,
            ],
            // timestamp.as_str(),
        })
    }

    // pub fn attach_to_document_body(&self, body: &web_sys::Element) -> Result<(), ApplicationError> {
    //     body.append_child(&self.ui_elements[0])
    //         .map_err(|e| ApplicationError::WebSysError {
    //             inner: e.as_string().unwrap_or("JS error".to_string()),
    //         })?;
    //     Ok(())
    // }
}

pub fn get_timestamp() -> arrayvec::ArrayString<16> {
    let date = js_sys::Date::new_0();
    let hours = date.get_hours();
    let minutes = date.get_minutes();

    let mut time_s = arrayvec::ArrayString::<16>::new();
    use std::fmt::Write;
    write!(time_s, "{:02}:{:02}", hours, minutes).unwrap();
    time_s
}
