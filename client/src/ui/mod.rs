use crate::errors::{ApplicationError, ApplicationResult};
use crate::ui::chat_entry::{ChatEntry, Sender};
use crate::ui::panel_bar::init_panel_bar;
use snafu::ResultExt;
use web_sys::window;
use wasm_bindgen::closure::Closure;
use wasm_bindgen::JsCast;

mod panel_bar;
mod chat_entry;
mod bottom_bar;

pub fn init_ui() -> ApplicationResult<()> {
    let window = window().ok_or_else(|| ApplicationError::WebSysError {
        inner: "Unable to get window".to_string(),
    })?;

    let document = window
        .document()
        .ok_or_else(|| ApplicationError::WebSysError {
            inner: "Unable to get document".to_string(),
        })?;

    let body = document
        .body()
        .ok_or_else(|| ApplicationError::WebSysError {
            inner: "Unable to get body".to_string(),
        })?;

    let left_section = create_element(ElementTagType::Div, Some("left-section"), None, &body, None)?;
    let right_section = create_element(ElementTagType::Div, Some("right-section"), None, &body, None)?;

    let chat_section = create_element(ElementTagType::Div, Some("chat-section"), None, &right_section, None)?;
    

    init_panel_bar(&document, &right_section).unwrap();
    ChatEntry::new(Sender::Me, 67, "OMG 6767", &chat_section).unwrap();
    ChatEntry::new(Sender::Other, 67, "OMG 6767", &chat_section).unwrap();
    ChatEntry::new(Sender::Other, 67, "OMG 6767", &chat_section).unwrap();
    ChatEntry::new(Sender::Other, 67, "OMG 6767", &chat_section).unwrap();
    ChatEntry::new(Sender::Other, 67, "OMG 6767", &chat_section).unwrap();
    ChatEntry::new(Sender::Other, 67, "OMG 6767", &chat_section).unwrap();
    ChatEntry::new(Sender::Other, 67, "OMG 6767", &chat_section).unwrap();
    ChatEntry::new(Sender::Other, 67, "OMG 6767", &chat_section).unwrap();
    ChatEntry::new(Sender::Other, 67, "OMG 6767", &chat_section).unwrap();
    ChatEntry::new(Sender::Other, 67, "OMG 6767", &chat_section).unwrap();
    ChatEntry::new(Sender::Other, 67, "OMG 6767", &chat_section).unwrap();
    ChatEntry::new(Sender::Me, 67, "OMG 6767", &chat_section).unwrap();
    ChatEntry::new(Sender::Other, 67, "OMG 6767", &chat_section).unwrap();
    ChatEntry::new(Sender::Other, 67, "OMG 6767", &chat_section).unwrap();
    ChatEntry::new(Sender::Other, 67, "OMG 6767", &chat_section).unwrap();
    ChatEntry::new(Sender::Other, 67, "OMG 6767", &chat_section).unwrap();
    ChatEntry::new(Sender::Other, 67, "OMG 6767", &chat_section).unwrap();
    ChatEntry::new(Sender::Other, 67, "OMG 6767", &chat_section).unwrap();
    ChatEntry::new(Sender::Other, 67, "OMG 6767", &chat_section).unwrap();
    ChatEntry::new(Sender::Other, 67, "OMG 6767", &chat_section).unwrap();
    ChatEntry::new(Sender::Other, 67, "OMG 6767", &chat_section).unwrap();
    ChatEntry::new(Sender::Me, 67, "OMG 6767", &chat_section).unwrap();
    ChatEntry::new(Sender::Other, 67, "OMG 6767", &chat_section).unwrap();
    ChatEntry::new(Sender::Other, 67, "OMG 6767", &chat_section).unwrap();
    ChatEntry::new(Sender::Other, 67, "OMG 6767", &chat_section).unwrap();
    ChatEntry::new(Sender::Other, 67, "OMG 6767", &chat_section).unwrap();
    ChatEntry::new(Sender::Other, 67, "OMG 6767", &chat_section).unwrap();
    ChatEntry::new(Sender::Other, 67, "OMG 6767", &chat_section).unwrap();
    ChatEntry::new(Sender::Other, 67, "OMG 6767", &chat_section).unwrap();
    ChatEntry::new(Sender::Me, 67, "OMG 6767", &chat_section).unwrap();
    ChatEntry::new(Sender::Other, 67, "OMG 6767", &chat_section).unwrap();
    ChatEntry::new(Sender::Other, 67, "OMG 6767", &chat_section).unwrap();
    ChatEntry::new(Sender::Other, 67, "OMG 6767", &chat_section).unwrap();
    ChatEntry::new(Sender::Other, 67, "OMG 6767", &chat_section).unwrap();
    ChatEntry::new(Sender::Other, 67, "OMG 6767", &chat_section).unwrap();
    ChatEntry::new(Sender::Other, 67, "OMG 6767", &chat_section).unwrap();
    ChatEntry::new(Sender::Other, 67, "OMG 6767", &chat_section).unwrap();
    ChatEntry::new(Sender::Me, 67, "OMG 6767", &chat_section).unwrap();
    ChatEntry::new(Sender::Other, 67, "OMG 6767", &chat_section).unwrap();
    ChatEntry::new(Sender::Other, 67, "OMG 6767", &chat_section).unwrap();
    ChatEntry::new(Sender::Other, 67, "OMG 6767", &chat_section).unwrap();
    ChatEntry::new(Sender::Other, 67, "OMG 6767", &chat_section).unwrap();
    ChatEntry::new(Sender::Other, 67, "OMG 6767", &chat_section).unwrap();
    ChatEntry::new(Sender::Other, 67, "OMG 6767", &chat_section).unwrap();
    ChatEntry::new(Sender::Other, 67, "OMG 6767", &chat_section).unwrap();
    ChatEntry::new(Sender::Other, 67, "OMG 6767", &chat_section).unwrap();
    ChatEntry::new(Sender::Me, 67, "OMG 6767", &chat_section).unwrap();
    ChatEntry::new(Sender::Other, 67, "OMG 6767", &chat_section).unwrap();
    ChatEntry::new(Sender::Other, 67, "OMG 6767", &chat_section).unwrap();
    ChatEntry::new(Sender::Other, 67, "OMG 6767", &chat_section).unwrap();
    ChatEntry::new(Sender::Other, 67, "OMG 6767", &chat_section).unwrap();
    ChatEntry::new(Sender::Other, 67, "OMG 6767", &chat_section).unwrap();
    ChatEntry::new(Sender::Other, 67, "OMG 6767", &chat_section).unwrap();
    ChatEntry::new(Sender::Other, 67, "OMG 6767", &chat_section).unwrap();
    ChatEntry::new(Sender::Other, 67, "OMG 6767", &chat_section).unwrap();
    ChatEntry::new(Sender::Me, 67, "OMG 6767", &chat_section).unwrap();
    ChatEntry::new(Sender::Other, 67, "OMG 6767", &chat_section).unwrap();
    ChatEntry::new(Sender::Other, 67, "OMG 6767", &chat_section).unwrap();
    ChatEntry::new(Sender::Other, 67, "OMG 6767", &chat_section).unwrap();
    ChatEntry::new(Sender::Other, 67, "OMG 6767", &chat_section).unwrap();
    ChatEntry::new(Sender::Other, 67, "OMG 6767", &chat_section).unwrap();
    ChatEntry::new(Sender::Other, 67, "OMG 6767", &chat_section).unwrap();
    ChatEntry::new(Sender::Other, 67, "OMG 6767", &chat_section).unwrap();
    ChatEntry::new(Sender::Other, 67, "OMG 6767", &chat_section).unwrap();
    ChatEntry::new(Sender::Me, 67, "OMG 6767", &chat_section).unwrap();
    ChatEntry::new(Sender::Other, 67, "OMG 6767", &chat_section).unwrap();
    ChatEntry::new(Sender::Other, 67, "OMG 6767", &chat_section).unwrap();
    ChatEntry::new(Sender::Other, 67, "OMG 6767", &chat_section).unwrap();
    ChatEntry::new(Sender::Other, 67, "OMG 6767", &chat_section).unwrap();
    ChatEntry::new(Sender::Other, 67, "OMG 6767", &chat_section).unwrap();
    ChatEntry::new(Sender::Other, 67, "OMG 6767", &chat_section).unwrap();
    ChatEntry::new(Sender::Other, 67, "OMG 6767", &chat_section).unwrap();
    ChatEntry::new(Sender::Me, 67, "OMG 6767 JAAAAAAAAAAAAAAAAAAAAAAAAAJAAAAAAAAAAAAAAAAAAAAAAAAAJAAAAAAAAAAAAAAAAAAAAAAAAAJAAAAAAAAAAAAAAAAAAAAAAAAAJAAAAAAAAAAAAAAAAAAAAAAAAAJAAAAAAAAAAAAAAAAAAAAAAAAAJAAAAAAAAAAAAAAAAAAAAAAAAAJAAAAAAAAAAAAAAAAAAAAAAAAAJAAAAAAAAAAAAAAAAAAAAAAAAAJAAAAAAAAAAAAAAAAAAAAAAAAA", &chat_section).unwrap();
    ChatEntry::new(Sender::Other, 67, "OMG 6767", &chat_section).unwrap();
    ChatEntry::new(Sender::Other, 67, "OMG 6767", &chat_section).unwrap();
    ChatEntry::new(Sender::Other, 67, "OMG 6767", &chat_section).unwrap();
    ChatEntry::new(Sender::Other, 67, "OMG 6767", &chat_section).unwrap();
    ChatEntry::new(Sender::Other, 67, "OMG 6767", &chat_section).unwrap();

    // create_button_element(&body, Some("NO WAY"), || {
    //     web_sys::window().unwrap().alert_with_message("NO WAY!!?!").unwrap();
    // })?;
    
    Ok(())
}

#[derive(Debug, Clone, Copy)]
pub enum ElementTagType {
    Div,
    P,
    Span,
    Button,
    Input,
    TextArea,
}
impl ElementTagType {
    fn as_str(&self) -> &str {
        match self {
            ElementTagType::Div => "div",
            ElementTagType::P => "p",
            ElementTagType::Span => "span",
            ElementTagType::Button => "button",
            ElementTagType::Input => "input",
            ElementTagType::TextArea => "textarea",
        }
    }
}

pub fn create_text_area_element(document: &web_sys::Document, id: Option<&str>, class: Option<&str>, append_to: &web_sys::Element, text_content: Option<&str>, placeholder: Option<&'static str>) -> ApplicationResult<web_sys::Element> {
    let element = create_element(ElementTagType::TextArea, id, class, append_to, text_content)?;
    
    if let Some(placeholder) = placeholder {
        element.set_attribute("placeholder", placeholder).unwrap();
    }
    
    Ok(element)
}

pub fn create_button_element(append_to: &web_sys::Element, text_content: Option<&str>, onclick: impl Fn() + 'static) -> ApplicationResult<web_sys::Element> {
    let document = web_sys::window()
        .ok_or_else(|| ApplicationError::WebSysError {
            inner: "Unable to get document".to_string(),
        })?
        .document()
        .ok_or_else(|| ApplicationError::WebSysError {
            inner: "Unable to get body".to_string(),
        })?;

    let element = document
        .create_element("button")
        .map_err(|e| ApplicationError::WebSysError {
            inner: e.as_string().unwrap_or("JS error".to_string()),
        })?;

    if let Some(text) = text_content {
        element.set_text_content(Some(text));
    }

    let callback = Closure::wrap(Box::new(onclick) as Box<dyn Fn()>);
    
    element
        .add_event_listener_with_callback(
            "click",
            callback.as_ref().unchecked_ref(),
        )
        .map_err(|e| ApplicationError::WebSysError {
            inner: e.as_string().unwrap_or("event listener failed".into()),
        })?;
    
    callback.forget();

    append_to.append_child(&element)
        .map_err(|e| ApplicationError::WebSysError {
            inner: e.as_string().unwrap_or("JS error".to_string()),
        })?;

    Ok(element)
}

pub fn create_text_entry_element(id: Option<&str>, class: Option<&str>, append_to: &web_sys::Element, text_content: Option<&str>, placeholder: Option<&'static str>, maxlength: Option<usize>) -> ApplicationResult<web_sys::Element> {
    let element = create_element(ElementTagType::Input, id, class, append_to, text_content)?;

    element.set_attribute("type", "text")
        .map_err(|e| ApplicationError::WebSysError {
            inner: e.as_string().unwrap_or("JS error".to_string()),
        })?;

    if let Some(placeholder) = placeholder {
        element.set_attribute("placeholder", placeholder)
            .map_err(|e| ApplicationError::WebSysError {
                inner: e.as_string().unwrap_or("JS error".to_string()),
            })?;
    }

    if let Some(maxlength) = maxlength {
        element.set_attribute("maxlength", &maxlength.to_string())
            .map_err(|e| ApplicationError::WebSysError {
                inner: e.as_string().unwrap_or("JS error".to_string()),
            })?;
    }

    Ok(element)
}

pub fn create_element(tag: ElementTagType, id: Option<&str>, class: Option<&str>, append_to: &web_sys::Element, text_content: Option<&str>) -> ApplicationResult<web_sys::Element> {
    let document = web_sys::window()
        .ok_or_else(|| ApplicationError::WebSysError {
            inner: "Unable to get document".to_string(),
        })?
        .document()
        .ok_or_else(|| ApplicationError::WebSysError {
            inner: "Unable to get body".to_string(),
        })?;

    let element = document
        .create_element(tag.as_str())
        .map_err(|e| ApplicationError::WebSysError {
            inner: e.as_string().unwrap_or("JS error".to_string()),
        })?;

    if let Some(id) = id {
        element.set_id(id);
    }

    if let Some(class) = class {
        element.set_class_name(class);
    }

    if let Some(text) = text_content {
        element.set_text_content(Some(text));
    }

    append_to.append_child(&element)
        .map_err(|e| ApplicationError::WebSysError {
            inner: e.as_string().unwrap_or("JS error".to_string()),
        })?;

    Ok(element)
}
