use std::sync::Arc;

use wasm_bindgen::{prelude::Closure, JsCast};

use crate::{errors::ApplicationResult, ui::{create_element, create_text_area_element, create_text_entry_element}};

pub fn init_panel_bar(document: &web_sys::Document, body: &web_sys::Element) -> ApplicationResult<()> {
    let panel_bar = create_element(super::ElementTagType::Div, Some("input-bar"), None, body, None)?;
    let chatbar = Arc::new(create_text_area_element(document, Some("chat-bar"), None, &panel_bar, None, Some("Enter Chat..."))?);

    let chatbar_clone = chatbar.clone();
    let listener = Closure::wrap(Box::new(move || {
        let el = chatbar_clone.dyn_ref::<web_sys::HtmlElement>().unwrap();
        el.set_attribute("placeholder", "").unwrap();
    }) as Box<dyn Fn()>);
    chatbar.add_event_listener_with_callback("focus", listener.as_ref().unchecked_ref()).unwrap();
    listener.forget();

    let chatbar_clone = chatbar.clone();
    let listener = Closure::wrap(Box::new(move || {
        let el = chatbar_clone.dyn_ref::<web_sys::HtmlElement>().unwrap();
        el.set_attribute("placeholder", "Enter Chat...").unwrap();
    }) as Box<dyn Fn()>);
    chatbar.add_event_listener_with_callback("blur", listener.as_ref().unchecked_ref()).unwrap();
    listener.forget();

    let chatbar_clone = chatbar.clone();
    let expand = Closure::wrap(Box::new(move || {
        let el = chatbar_clone.dyn_ref::<web_sys::HtmlElement>().unwrap();
        let style = el.style();
        style.set_property("height", "36px").unwrap();
        let scroll_h = el.scroll_height();
        let clamped = scroll_h.min(300);
        style.set_property("height", &format!("{}px", clamped)).unwrap();
    }) as Box<dyn Fn()>);

    chatbar
        .add_event_listener_with_callback("input", expand.as_ref().unchecked_ref())
        .unwrap();
    expand.forget();

    Ok(())
}