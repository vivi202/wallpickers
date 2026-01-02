use crate::app::web_sys::Document;
use crate::app::web_sys::HtmlStyleElement;
use leptos::prelude::*;
use leptos::task::spawn_local;
use leptos::web_sys;
use serde::{Deserialize, Serialize};
use serde_wasm_bindgen::to_value;
use wasm_bindgen::prelude::*;

#[wasm_bindgen]
extern "C" {
    #[wasm_bindgen(js_namespace = ["window", "__TAURI__", "core"])]
    async fn invoke(cmd: &str, args: JsValue) -> JsValue;
    #[wasm_bindgen(js_namespace = ["window", "__TAURI__", "event"])]
    async fn listen(event: &str, handler: &js_sys::Function) -> JsValue;
}

#[derive(Serialize, Deserialize)]
struct SelectWallpaperArgs<'a> {
    path: &'a str,
}

#[derive(Serialize, Deserialize)]
struct EmptyArgs {}

async fn load_css() -> Result<(), String> {
    let args = to_value(&EmptyArgs {}).unwrap();
    let result = invoke("load_user_css", args).await;
    let theme_str: String = serde_wasm_bindgen::from_value(result).unwrap();
    const STYLE_ID: &str = "dynamic-config-css";
    let document: Document = web_sys::window()
        .ok_or("no window")?
        .document()
        .ok_or("no document")?;
    let style = document
        .get_element_by_id(STYLE_ID)
        .unwrap_or_else(|| {
            let style = document.create_element("style").unwrap();
            style.set_id(STYLE_ID);
            document.head().unwrap().append_child(&style).unwrap();
            style
        })
        .dyn_into::<HtmlStyleElement>()
        .unwrap();

    style.set_inner_html(&theme_str);

    Ok(())
}

async fn get_wallpapers_thumbnails() -> Vec<String> {
    let args = to_value(&EmptyArgs {}).unwrap();
    let result = invoke("list_wallpapers", args).await;
    let list: Vec<String> = serde_wasm_bindgen::from_value(result).unwrap();
    list
}

fn css_hotreload() {
    spawn_local(async {
        let _ = load_css().await;
    });
    spawn_local(async {
        let handler = Closure::<dyn FnMut(JsValue)>::new(move |_| {
            spawn_local(async move {
                let _ = load_css().await;
            });
        });

        let _unlisten = listen("user-css-updated", handler.as_ref().unchecked_ref()).await;
        handler.forget();
    });
}

#[component]
pub fn WallpaperThumbnail(path: String) -> impl IntoView {
    view! {
                                    <div class="image-container"
                                    on:click=move |_| {
                                    let path = path.clone();
                                    spawn_local(async move {
                                        let args = to_value(&SelectWallpaperArgs { path: &path }).unwrap();
                                        invoke("select_wallpaper", args).await;
                                    });
                                    }
                                >
                            <img class="thumbnail"
                                src={
                                    let path = path.clone();
                                    move || format!("asset://localhost/{}", path)
                                }
                            />
                             </div>

    }
}

#[component]
pub fn App() -> impl IntoView {
    let wallpapers: LocalResource<Vec<String>> =
        LocalResource::new(|| async move { get_wallpapers_thumbnails().await });

    css_hotreload();

    view! {
        <main class="main-container">
            <Suspense fallback= move || view! { <p>"Loading wallpapers…"</p> }>
                <div class="thumbnails-container">
                    { move || Suspend::new(async move {
                        let wallpapers = wallpapers.await;
                            wallpapers.iter().cloned()
                                .map(|path|  {
                                    view! {
                                     <WallpaperThumbnail path=path/>
                                }
                            }).collect::<Vec<_>>()
                        }
                    )
            }
                    </div>
            </Suspense>
        </main>
    }
}
