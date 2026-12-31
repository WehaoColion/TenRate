//! 3.0.3.149 - Separate cold starts from the timing of a hosted locale change.
//! One start per trial. Never relaunch a failed trial or score a launcher screen.
mod android_fresh_hierarchy;
use std::{env,fs,path::Path,process::Command,thread::sleep,time::{Duration,Instant}};
const PKG:&str="com.ofairyo.gridtimer";
const MAIN:&str="com.ofairyo.gridtimer/.MainActivity";

fn adb(args:&[&str])->Result<String,String>{
    let r=Command::new("timeout").args(["-k","2s","35s","adb","-e"]).args(args).output().map_err(|e|e.to_string())?;
    if !r.status.success(){return Err(format!("adb {args:?}: {} {}",r.status,String::from_utf8_lossy(&r.stderr)));}
    Ok(String::from_utf8_lossy(&r.stdout).trim().to_string())
}
fn value(k:&str)->Result<String,String>{env::var(k).map_err(|e|e.to_string())}
fn verify_guest()->Result<(),String>{
    if value("GITHUB_ACTIONS")?!="true" || value("RUNNER_ENVIRONMENT")?!="github-hosted" ||
        value("CASE")?!="cold_starts" || !adb(&["get-serialno"])?.starts_with("emulator-") ||
        adb(&["shell","getprop","ro.kernel.qemu"])?!="1" ||
        adb(&["shell","getprop","ro.build.version.sdk"])?!=value("API")? {
        return Err("Use the disposable Actions emulator only".into());
    }
    let installed=adb(&["shell","pm","path",PKG])?;
    let path=installed.strip_prefix("package:/data/app/").ok_or("No installed base")?;
    if !path.ends_with("/base.apk") || !path.bytes().all(|c| c.is_ascii_alphanumeric() || b"_-/~=".contains(&c) || c==b'.') {
        return Err("Unexpected split package".into());
    }
    let digest=adb(&["shell","sha256sum",&format!("/data/app/{path}")])?;
    if digest.split_whitespace().next()!=Some(value("APK_SHA256")?.as_str()){return Err("Unexpected installed digest".into());}
    Ok(())
}
fn save(root:&Path,name:&str,data:&str)->Result<(),String>{
    fs::write(root.join(name),data).map_err(|e|e.to_string())
}
fn ui()->Result<String,String>{
    android_fresh_hierarchy::fresh_hierarchy(adb,"/sdcard/tenrate_cold_start.xml",3)
}
fn is_app(raw:&str)->bool{
    raw.contains("package=\"com.ofairyo.gridtimer\"") && raw.contains("resource-id=\"game_timer_mode_work\"") &&
        raw.contains("resource-id=\"focus_timer_start\"")
}
// Keep an independent, bounded log stream before and throughout *one* trial.
// A dump of the last N messages may lose the opening tag during package reset.
// Nothing below replays a launch or a user action.
struct TrialLog {
    child: std::process::Child,
    path: std::path::PathBuf,
    begin: String,
    end: String,
}
impl Drop for TrialLog {
    fn drop(&mut self) {
        let _=self.child.kill();
        let _=self.child.wait();
        let _=fs::remove_file(&self.path);
    }
}
impl TrialLog {
    fn ready(&mut self,tag:&str)->Result<String,String>{
        let start=Instant::now();
        loop {
            if let Some(status)=self.child.try_wait().map_err(|e|e.to_string())? {
                return Err(format!("device log closed before {tag}: {status}"));
            }
            let bytes=fs::read(&self.path).map_err(|e|e.to_string())?;
            let s=String::from_utf8_lossy(&bytes);
            if s.lines().any(|l|l.contains("TenRateTrial") && l.trim_end().ends_with(tag)){return Ok(s.into_owned());}
            if start.elapsed()>Duration::from_secs(8){return Err(format!("Missing {tag} in {} captured bytes",bytes.len()));}
            sleep(Duration::from_millis(100));
        }
    }
    fn start(tag:&str)->Result<Self,String>{
        let path=Path::new(&value("RUNNER_TEMP")?).join(format!("cold-{}-{tag}.log",std::process::id()));
        let file=fs::OpenOptions::new().write(true).create_new(true).open(&path).map_err(|e|e.to_string())?;
        let child=Command::new("adb").args(["-e","logcat","-b","main","-b","system","-b","events","-b","crash","-v","threadtime","-T","1"])
            .stdout(file).spawn().map_err(|e|e.to_string())?;
        let mut stream=Self{child,path,begin:format!("begin_{tag}"),end:format!("end_{tag}")};
        sleep(Duration::from_millis(650));
        let marker=stream.begin.clone();
        adb(&["shell","log","-t","TenRateTrial",&marker])?;
        stream.ready(&marker)?;
        Ok(stream)
    }
    fn finish(mut self,path:&Path)->Result<String,String>{
        let end=self.end.clone();
        adb(&["shell","log","-t","TenRateTrial",&end])?;
        let log=self.ready(&end)?;
        let begin=log.lines().find(|l|l.contains("TenRateTrial") && l.trim_end().ends_with(&self.begin)).ok_or("Missing opening marker")?;
        let finish=log.lines().find(|l|l.contains("TenRateTrial") && l.trim_end().ends_with(&end)).ok_or("Missing closing marker")?;
        let (_,tail)=log.split_once(begin).ok_or("Missing opening line")?;
        let (segment,_)=tail.split_once(finish).ok_or("Out-of-order marker")?;
        save(path,"markers.txt",&format!("{begin}\n{finish}\nlines={}\n",segment.lines().count()))?;
        Ok(segment.to_owned())
    }
}

fn main()->Result<(),String>{
    verify_guest()?;
    let root=Path::new("evidence");
    let mut rows=String::from("trial,condition,launch_ms,status_ok,activity,screen,app_controls,version,pid,clean,pass\n");
    let mut failures=vec![];
    // Counterbalance the ordering of the two reset treatments. Repeat the
    // process-only cold launch without any data reset at the end of each pair.
    let mut trials=vec!["initial"];
    for pair in 0..6 {
        trials.extend(if pair%2==0 {["immediate","settled","preserved"]} else {["settled","immediate","preserved"]});
    }
    for (i,condition) in trials.iter().enumerate() {
        verify_guest()?;
        let tag=format!("trial_{i:02}_{condition}");
        let path=root.join(&tag);
        fs::create_dir_all(&path).map_err(|e|e.to_string())?;
        let stream=TrialLog::start(&tag)?;
        match *condition {
            "preserved"=>{adb(&["shell","am","force-stop",PKG])?;}
            "initial"=>{adb(&["shell","cmd","locale","set-app-locales",PKG,"--locales","zh-CN"])?;}
            "immediate" | "settled"=>{
                if adb(&["shell","pm","clear",PKG])?!="Success" {return Err("Fixture reset failed".into());}
                adb(&["shell","cmd","locale","set-app-locales",PKG,"--locales","zh-CN"])?;
                if *condition=="settled" {
                    for n in 0..2 {
                        let state=adb(&["shell","cmd","locale","get-app-locales",PKG])?;
                        save(&path,&format!("locale_{n}.txt"),&state)?;
                        if !state.contains("zh-CN"){return Err("Unsettled test locale".into());}
                        if n==0 {sleep(Duration::from_secs(1));}
                    }
                }
            }
            _=>return Err("Unexpected condition".into()),
        }
        let started=Instant::now();
        let response=adb(&["shell","am","start","-W","-n",MAIN]).unwrap_or_else(|e|e);
        let elapsed=started.elapsed().as_millis();
        save(&path,"launch.txt",&response)?;
        sleep(Duration::from_secs(7));
        let mut xml=ui().unwrap_or_else(|e|e);
        if xml.contains("permissioncontroller") && xml.to_ascii_lowercase().contains("tenfold") &&
            (xml.contains("notifications") || xml.contains("通知")) {
            save(&path,"notification.xml",&xml)?;
            let action=xml.split("<node ").filter_map(|n|n.split('>').next())
                .find(|n|n.contains(":id/permission_allow_button\"") && n.contains("enabled=\"true\"") &&
                    n.contains("permissioncontroller")).ok_or("Notification choice not found")?;
            let bounds=action.split_once("bounds=\"").ok_or("Missing permission location")?.1
                .split('"').next().ok_or("Missing permission bounds")?;
            let xy:Vec<u32>=bounds.split(|c:char| !c.is_ascii_digit()).filter_map(|part|part.parse().ok()).collect();
            if xy.len()!=4 || xy[0]>=xy[2] || xy[1]>=xy[3] {return Err("Invalid permission location".into());}
            adb(&["shell","input","tap",&((xy[0]+xy[2])/2).to_string(),&((xy[1]+xy[3])/2).to_string()])?;
            sleep(Duration::from_secs(2));
            xml=ui().unwrap_or_else(|e|e);
        }
        save(&path,"home.xml",&xml)?;
        let pid=adb(&["shell","pidof",PKG]).ok().and_then(|v|v.split_whitespace().next()?.parse::<u32>().ok()).unwrap_or(0);
        let window=adb(&["shell","dumpsys","window","windows"])?;
        let window=window.lines().filter(|l|l.contains("mCurrentFocus") || l.contains("mFocusedApp")).collect::<Vec<_>>().join("\n");
        save(&path,"window.txt",&window)?;
        let current=stream.finish(&path)?;
        let events=current.lines().filter(|l|l.contains(PKG) || l.contains("StartupLatency: ready") ||
            l.contains("FATAL EXCEPTION") || l.contains("am_anr") || l.contains("am_crash")).collect::<Vec<_>>().join("\n");
        save(&path,"events.txt",&events)?;
        let clean=!events.lines().any(|l|l.contains(PKG) && (l.contains("am_crash") || l.contains("am_anr") || l.contains("ANR in "))) &&
            !events.contains("FATAL EXCEPTION");
        let ok=response.lines().any(|l|l.trim()=="Status: ok");
        let activity=response.lines().any(|l|l.trim().starts_with("Activity: ") && l.contains(PKG) && l.contains("MainActivity"));
        let screen=if xml.contains("package=\"com.ofairyo.gridtimer\"") {"app"}
            else if xml.contains("nexuslauncher") {"launcher"}
            else if xml.contains("permissioncontroller") {"permission"}
            else {"other"};
        let controls=is_app(&xml);
        let version=xml.contains(&format!("v{}",value("EXPECTED_KNOWLEDGE_MOVE_VERSION")?));
        let pass=ok && activity && controls && version && pid!=0 && clean;
        if !pass {failures.push(tag);}
        let line=format!("{i},{condition},{elapsed},{ok},{activity},{screen},{controls},{version},{pid},{clean},{pass}");
        println!("{line}");
        rows.push_str(&line);
        rows.push('\n');
        save(root,"trials.csv",&rows)?;
    }
    verify_guest()?;
    let report=format!("Single starts tested: {}\nFailed trials: {failures:?}\n",trials.len());
    save(root,"report.md",&report)?;
    if failures.is_empty(){Ok(())}else{Err(report)}
}
