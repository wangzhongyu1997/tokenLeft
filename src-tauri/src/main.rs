#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]
mod providers;
mod history;
use providers::Account;
use serde::{Deserialize,Serialize};
use std::{sync::Mutex,time::{Duration,Instant},fs};
use tauri::{Manager,PhysicalPosition,menu::{Menu,MenuItem},tray::{TrayIconBuilder,TrayIconEvent,MouseButton,MouseButtonState}};
use tauri_plugin_global_shortcut::{GlobalShortcutExt,ShortcutState};

#[derive(Clone,Serialize,Deserialize)]
#[serde(rename_all="camelCase")]
struct Config { accounts:Vec<Account>, interval:u64, dock:bool, pinned:bool, shortcut:String, yellow:f64, red:f64, money_yellow:f64, money_red:f64, position:Option<(i32,i32)>, #[serde(default="default_theme")] theme:String, #[serde(default="default_opacity")] opacity:f64 }
fn default_theme()->String{"lavender".into()}
fn default_opacity()->f64{1.0}
impl Default for Config {fn default()->Self {Self{accounts:vec![Account{id:"codex-local".into(),name:"Codex".into(),provider:"codex".into(),port:None,region:None,remaining:None,total:None,unit:None,reset:None}],interval:300,dock:true,pinned:false,shortcut:"Ctrl+Alt+T".into(),yellow:30.,red:10.,money_yellow:20.,money_red:5.,position:None,theme:default_theme(),opacity:default_opacity()}}}
struct Dock {edge:Option<&'static str>, anchor:(i32,i32), tucked:bool, outside:Option<Instant>, paused:bool,animating:bool,generation:u64}
struct State { config:Mutex<Config>, dock:Mutex<Dock> }
fn save(app:&tauri::AppHandle,c:&Config)->Result<(),String>{let dir=app.path().app_config_dir().map_err(|e|e.to_string())?;fs::create_dir_all(&dir).map_err(|e|e.to_string())?;let path=dir.join("settings.json");let tmp=dir.join("settings.tmp");fs::write(&tmp,serde_json::to_vec_pretty(c).map_err(|e|e.to_string())?).map_err(|e|e.to_string())?;fs::rename(tmp,path).map_err(|e|e.to_string())}
fn slide_position(app:&tauri::AppHandle,w:&tauri::WebviewWindow,d:&mut Dock,target:(i32,i32)){
    let from=w.outer_position().unwrap_or(PhysicalPosition::new(target.0,target.1));
    d.generation+=1;let generation=d.generation;d.animating=true;
    let app=app.clone();let w=w.clone();
    std::thread::spawn(move||{
        let start=Instant::now();
        loop {
            {let state=app.state::<State>();if state.dock.lock().unwrap().generation!=generation{return;}}
            let t=(start.elapsed().as_secs_f64()/0.18).min(1.0);
            let eased=1.0-(1.0-t).powi(3);
            let x=(from.x as f64+(target.0-from.x) as f64*eased).round() as i32;
            let y=(from.y as f64+(target.1-from.y) as f64*eased).round() as i32;
            if w.set_position(PhysicalPosition::new(x,y)).is_err(){break;}
            if t>=1.0{break;} std::thread::sleep(Duration::from_millis(12));
        }
        let state=app.state::<State>();let mut dock=state.dock.lock().unwrap();if dock.generation==generation{dock.animating=false;dock.outside=None;}
    });
}
fn reveal(app:&tauri::AppHandle,focus:bool){if let Some(w)=app.get_webview_window("main"){let state=app.state::<State>();let mut d=state.dock.lock().unwrap();if d.tucked{let target=d.anchor;d.tucked=false;slide_position(app,&w,&mut d,target);}d.outside=None;let _=w.show();if focus{let _=w.set_focus();}}}
fn register(app:&tauri::AppHandle,key:&str)->Result<(),String>{app.global_shortcut().on_shortcut(key,|app,_,event|{if event.state==ShortcutState::Pressed {let w=app.get_webview_window("main").unwrap();let tucked=app.state::<State>().dock.lock().unwrap().tucked;if !w.is_visible().unwrap_or(false)||tucked{reveal(app,true);}else{let _=w.hide();}}}).map_err(|e|format!("快捷键注册失败：{e}"))}
#[tauri::command] fn get_config(state:tauri::State<State>)->Config{state.config.lock().unwrap().clone()}
#[tauri::command] fn save_config(app:tauri::AppHandle,config:Config)->Result<(),String>{
    if !config.opacity.is_finite() || !(0.4..=1.0).contains(&config.opacity) || !["lavender","ocean","forest","rose","midnight"].contains(&config.theme.as_str()){return Err("无效的外观设置".into());}
    if config.interval<30||config.interval>86400||config.red<0.||config.red>=config.yellow||config.yellow>100.||config.money_red<0.||config.money_red>=config.money_yellow{return Err("请检查刷新间隔和阈值".into());}
    let old=app.state::<State>().config.lock().unwrap().clone();
    if old.shortcut!=config.shortcut{register(&app,&config.shortcut)?;if let Err(e)=save(&app,&config){let _=app.global_shortcut().unregister(config.shortcut.as_str());return Err(e);}let _=app.global_shortcut().unregister(old.shortcut.as_str());}else{save(&app,&config)?;}
    if let Some(w)=app.get_webview_window("main"){let _=w.set_always_on_top(config.pinned);}
    if !config.dock{reveal(&app,false);app.state::<State>().dock.lock().unwrap().edge=None;}
    *app.state::<State>().config.lock().unwrap()=config;Ok(())
}
#[tauri::command] fn save_secret(id:String,secret:String)->Result<(),String>{if secret.trim().is_empty(){return Err("凭据不能为空".into());}keyring::Entry::new("TokenLeft",&id).map_err(|_|"无法访问凭据管理器")?.set_password(secret.trim()).map_err(|_|"保存凭据失败".into())}
#[tauri::command] fn delete_secret(id:String)->Result<(),String>{match keyring::Entry::new("TokenLeft",&id).map_err(|_|"无法访问凭据管理器")?.delete_credential(){Ok(())|Err(keyring::Error::NoEntry)=>Ok(()),Err(_)=>Err("删除凭据失败".into())}}
#[tauri::command] async fn fetch_account(app:tauri::AppHandle,account:Account)->Result<providers::Snapshot,String>{let mut snapshot=providers::fetch(account).await?;let copy=snapshot.clone();let result=tauri::async_runtime::spawn_blocking(move||history::record(&app,&copy)).await;if !matches!(result,Ok(Ok(()))){snapshot.note=Some(format!("{} 历史保存失败，请检查本地存储权限。",snapshot.note.unwrap_or_default()));}Ok(snapshot)}
#[tauri::command] async fn get_history(app:tauri::AppHandle,id:String)->Result<Vec<history::Sample>,String>{tauri::async_runtime::spawn_blocking(move||history::read(&app,&id)).await.map_err(|e|e.to_string())?}
#[tauri::command] fn pause_dock(state:tauri::State<State>,paused:bool){state.dock.lock().unwrap().paused=paused;}
fn dock_tick(app:&tauri::AppHandle){
    let state=app.state::<State>();if !state.config.lock().unwrap().dock{return;}
    let Some(w)=app.get_webview_window("main") else{return};if !w.is_visible().unwrap_or(false){return;}
    let Ok(pos)=w.outer_position() else{return};let Ok(size)=w.outer_size() else{return};let Ok(cursor)=w.cursor_position() else{return};let Ok(Some(mon))=w.current_monitor() else{return};
    let mp=mon.position();let ms=mon.size();let left=mp.x;let top=mp.y;let right=left+ms.width as i32;let width=size.width as i32;let height=size.height as i32;
    let mut d=state.dock.lock().unwrap();if d.paused||d.animating{return;}
    if !d.tucked{
        let edge=if (pos.x-left).abs()<=14 {Some("left")}else if (pos.x+width-right).abs()<=14 {Some("right")}else if (pos.y-top).abs()<=14 {Some("top")}else{None};
        d.edge=edge;d.anchor=(match edge{Some("left")=>left,Some("right")=>right-width,_=>pos.x},if edge==Some("top"){top}else{pos.y});
    }
    let inside=cursor.x>=pos.x as f64&&cursor.x<(pos.x+width) as f64&&cursor.y>=pos.y as f64&&cursor.y<(pos.y+height) as f64;
    if d.tucked {if inside{let target=d.anchor;d.tucked=false;slide_position(app,&w,&mut d,target);d.outside=None;}}else if inside{d.outside=None;}else if let Some(edge)=d.edge{
        let since=*d.outside.get_or_insert_with(Instant::now);if since.elapsed()>Duration::from_millis(650){let (x,y)=match edge{"left"=>(left-width+5,d.anchor.1),"right"=>(right-5,d.anchor.1),_=>(d.anchor.0,top-height+5)};d.tucked=true;slide_position(app,&w,&mut d,(x,y));}
    }
}
fn main(){tauri::Builder::default()
    .plugin(tauri_plugin_autostart::Builder::new().args(["--background"]).build())
    .plugin(tauri_plugin_global_shortcut::Builder::new().build())
    .invoke_handler(tauri::generate_handler![get_config,save_config,save_secret,delete_secret,fetch_account,get_history,pause_dock])
    .setup(|app|{
        let path=app.path().app_config_dir()?.join("settings.json");let config=fs::read(path).ok().and_then(|b|serde_json::from_slice::<Config>(&b).ok()).unwrap_or_default();
        let w=app.get_webview_window("main").unwrap();let _=w.set_always_on_top(config.pinned);
        if let Some((x,y))=config.position{if w.available_monitors()?.iter().any(|m|x>=m.position().x&&x+340<=m.position().x+m.size().width as i32&&y>=m.position().y&&y+100<=m.position().y+m.size().height as i32){let _=w.set_position(PhysicalPosition::new(x,y));}}
        app.manage(State{config:Mutex::new(config.clone()),dock:Mutex::new(Dock{edge:None,anchor:(0,0),tucked:false,outside:None,paused:false,animating:false,generation:0})});
        if let Err(e)=register(app.handle(),&config.shortcut){eprintln!("{e}");}
        let show=MenuItem::with_id(app,"show","显示面板",true,None::<&str>)?;let hide=MenuItem::with_id(app,"hide","隐藏面板",true,None::<&str>)?;let quit=MenuItem::with_id(app,"quit","退出 TokenLeft",true,None::<&str>)?;
        let menu=Menu::with_items(app,&[&show,&hide,&quit])?;
        let mut rgba=vec![0u8;32*32*4];for y in 3..29{for x in 3..29{let i=(y*32+x)*4;rgba[i]=100;rgba[i+1]=92;rgba[i+2]=235;rgba[i+3]=255;}}for y in 9..24{for x in 14..18{let i=(y*32+x)*4;rgba[i..i+4].copy_from_slice(&[255,255,255,255]);}}for y in 8..12{for x in 8..24{let i=(y*32+x)*4;rgba[i..i+4].copy_from_slice(&[255,255,255,255]);}}
        TrayIconBuilder::new().icon(tauri::image::Image::new_owned(rgba,32,32)).tooltip("TokenLeft · AI 额度").menu(&menu).show_menu_on_left_click(false).on_menu_event(|app,event|match event.id.as_ref(){"show"=>reveal(app,true),"hide"=>{let _=app.get_webview_window("main").unwrap().hide();},"quit"=>app.exit(0),_=>{}}).on_tray_icon_event(|tray,event|{if matches!(event,TrayIconEvent::Click{button:MouseButton::Left,button_state:MouseButtonState::Up,..}){reveal(tray.app_handle(),true);}}).build(app)?;
        if std::env::args().any(|a|a=="--background"){let _=w.hide();}
        let handle=app.handle().clone();std::thread::spawn(move||loop{std::thread::sleep(Duration::from_millis(200));dock_tick(&handle);});
        Ok(())
    }).on_window_event(|window,event|match event{
        tauri::WindowEvent::CloseRequested{api,..}=>{api.prevent_close();let _=window.hide();},
        tauri::WindowEvent::Moved(p)=>{let state=window.state::<State>();if let Ok(dock)=state.dock.try_lock(){if !dock.tucked&&!dock.animating{let mut c=state.config.lock().unwrap();c.position=Some((p.x,p.y));let _=save(window.app_handle(),&c);}};},_=>{}
    }).run(tauri::generate_context!()).expect("无法启动 TokenLeft");}
#[cfg(test)]
mod appearance_tests {
    use super::*;
    #[test] fn existing_settings_keep_accounts_and_get_appearance_defaults(){
        let original=Config::default();let mut value=serde_json::to_value(&original).unwrap();
        value.as_object_mut().unwrap().remove("theme");value.as_object_mut().unwrap().remove("opacity");
        let restored:Config=serde_json::from_value(value).unwrap();
        assert_eq!(restored.theme,"lavender");assert_eq!(restored.opacity,1.0);assert_eq!(restored.accounts[0].id,original.accounts[0].id);
    }
}