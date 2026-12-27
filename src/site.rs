pub const PAGE: &str = r###"<!doctype html>
<html lang="en">
<head>
<meta charset="utf-8"><meta name="viewport" content="width=device-width,initial-scale=1">
<meta name="theme-color" content="#090909">
<meta name="description" content="Aether — software, tools and systems.">
<title>Aether</title>
<link rel="icon" type="image/webp" href="/assets/aether-icon.webp">
<link rel="preconnect" href="https://fonts.googleapis.com"><link rel="preconnect" href="https://fonts.gstatic.com" crossorigin>
<link href="https://fonts.googleapis.com/css2?family=Space+Grotesk:wght@400;500;600;700&display=swap" rel="stylesheet">
<style>

:root{color-scheme:dark;--bg:#090909;--text:#e8e8e8;--muted:#929292;--line:#252525;--font:'Chewy',cursive}
*{box-sizing:border-box;font-family:var(--font);font-weight:400}
html{background:var(--bg);scroll-behavior:smooth}
body{margin:0;background:var(--bg);color:var(--text);-webkit-font-smoothing:antialiased}
a{color:inherit;text-decoration:none}
a:focus-visible{outline:2px solid #aaa;outline-offset:4px}
.page{width:min(100% - 48px,760px);margin:auto;padding:42px 0 65px}
header{display:flex;align-items:center;justify-content:space-between;padding-bottom:20px;border-bottom:1px solid var(--line)}
.brand{display:inline-flex;align-items:center;gap:11px;min-height:38px}
.brand img{display:block;width:36px;height:36px;object-fit:contain;flex:0 0 36px;border-radius:9px}
.brand span{font-size:22px;letter-spacing:.1px}
.header-art{width:112px;height:54px;display:block;object-fit:cover;object-position:center;border-radius:999px;border:1px solid #343434}
.profile{display:flex;align-items:center;justify-content:space-between;gap:20px;margin:34px 0 32px}
.identity{display:flex;align-items:center;gap:13px;min-width:0}
.avatar-wrap{position:relative;flex:0 0 58px;width:58px;height:58px}
.avatar{display:block;width:58px;height:58px;border-radius:50%;object-fit:cover;background:#171717;border:1px solid #303030}
.presence{position:absolute;width:13px;height:13px;right:0;bottom:1px;border:2px solid var(--bg);border-radius:50%;background:#777}
.presence.online{background:#43c982}.presence.idle{background:#e5b94c}.presence.dnd{background:#ed5555}
.username{font-size:23px;line-height:1.15;letter-spacing:-.2px}
.userstatus{font-size:14px;color:var(--muted);margin-top:4px}
.socials{display:flex;align-items:center;gap:17px}
.social{display:grid;place-items:center;width:25px;height:28px;opacity:.94;transition:transform .18s ease,opacity .18s ease}
.social:hover{transform:translateY(-2px);opacity:1}
.social svg{width:23px;height:23px;display:block}
.intro{margin:0 0 65px;color:#c5c5c5;font-size:clamp(21px,3vw,27px);line-height:1.68;letter-spacing:-.2px}
.intro strong{color:#f1f1f1;font-weight:400}
.section{margin-top:64px}
.section-head{display:flex;align-items:center;justify-content:space-between;gap:18px;margin-bottom:26px}
.section-title{font-size:19px;color:#a4a4a4;margin:0}
.section-link{font-size:16px;color:#aaa}.section-link:hover{color:#fff}
.project{display:flex;align-items:flex-start;gap:13px;margin:0 0 24px}
.project-image{width:38px;height:38px;flex:0 0 38px;object-fit:contain;border:1px solid #303030;border-radius:9px;background:#141414;padding:4px}
.project-copy{min-width:0;color:#c2c2c2;font-size:19px;line-height:1.65}
.project-copy a{display:inline-flex;align-items:center;gap:7px;padding:1px 9px 2px;border:1px solid #343434;border-radius:8px;background:#151515;color:#eee;white-space:nowrap;vertical-align:baseline;line-height:1.45}
.project-copy a:hover{border-color:#666}
.project-copy a img{width:19px;height:19px;object-fit:contain}
.work{display:grid;grid-template-columns:1fr auto;gap:15px;align-items:center;padding:2px 0}
.work-main{display:flex;align-items:center;gap:13px}
.work-icon{display:block;width:42px;height:42px;object-fit:contain;border-radius:10px}
.work-title{font-size:20px}.work-sub{font-size:15px;color:#888;margin-top:3px}.work-date{color:#888;font-size:14px}
footer{margin-top:75px;padding-top:18px;border-top:1px solid var(--line);display:flex;justify-content:flex-start;color:#777;font-size:13px}
#snow{position:fixed;inset:0;width:100%;height:100%;pointer-events:none;z-index:5}


@media(prefers-reduced-motion:reduce){html{scroll-behavior:auto}.social{transition:none}}


/* Compact music controls and responsive layout */
html,body{width:100%;max-width:100%;overflow-x:hidden}
.page{width:min(760px,calc(100% - 40px));padding:34px 0 55px}
header{display:grid;grid-template-columns:minmax(0,1fr) minmax(72px,auto) minmax(0,1fr);align-items:center;column-gap:10px;position:relative;padding-bottom:17px}
.brand{justify-self:start;min-width:0;gap:9px}
.brand img{width:34px;height:34px;flex-basis:34px}
.brand span{font-size:21px;white-space:nowrap}
.header-art{justify-self:end;width:104px;height:50px;max-width:100%;object-fit:cover}
.music-shell{position:relative;z-index:25;justify-self:center;min-width:0;max-width:100%;font-family:Arial,Helvetica,sans-serif}
.music-island{display:flex;align-items:center;justify-content:flex-start;gap:8px;width:clamp(142px,20vw,190px);max-width:100%;min-width:0;padding:6px 10px;border:1px solid rgba(255,255,255,.13);border-radius:999px;background:rgba(255,255,255,.055);box-shadow:inset 0 1px 0 rgba(255,255,255,.09);backdrop-filter:blur(18px) saturate(1.3);-webkit-backdrop-filter:blur(18px) saturate(1.3);color:#e9e9ec;cursor:pointer;text-align:left;transition:background .18s,border-color .18s;overflow:hidden}
.music-island:hover,.music-island[aria-expanded=true]{background:rgba(255,255,255,.105);border-color:rgba(255,255,255,.24)}
.music-island-art{width:32px;height:32px;flex:0 0 32px;display:block;object-fit:cover;border-radius:8px;background:#242126}
.music-island-copy{display:flex;flex:1;min-width:0;flex-direction:column;gap:3px}
.music-island-title{display:block;max-width:100%;overflow:hidden;text-overflow:ellipsis;white-space:nowrap;font:650 11px/1.1 Arial,sans-serif;color:#f4f4f5}
.music-island-artist{display:block;max-width:100%;overflow:hidden;text-overflow:ellipsis;white-space:nowrap;font:10px/1.1 Arial,sans-serif;color:rgba(255,255,255,.53)}
.music-island:focus-visible,.music-btn:focus-visible,.lyrics-action:focus-visible,.lyrics-close:focus-visible{outline:2px solid #fff;outline-offset:3px}
.music-panel{position:absolute;left:50%;top:calc(100% + 12px);transform:translateX(-50%);width:min(310px,calc(100vw - 26px));padding:13px;border:1px solid rgba(255,255,255,.16);border-radius:19px;background:linear-gradient(145deg,rgba(40,40,45,.96),rgba(13,13,16,.97));box-shadow:0 22px 65px rgba(0,0,0,.62),inset 0 1px 0 rgba(255,255,255,.12);backdrop-filter:blur(30px) saturate(1.6);-webkit-backdrop-filter:blur(30px) saturate(1.6);color:#f5f5f6;font-family:Arial,Helvetica,sans-serif}
.music-panel[hidden]{display:none!important}
.music-panel-head{display:flex;justify-content:space-between;align-items:center;gap:10px;margin:1px 2px 11px}
.music-panel-track{min-width:0;display:flex;flex-direction:column;gap:3px;font:600 12px Arial,sans-serif;white-space:nowrap;overflow:hidden;text-overflow:ellipsis}
.music-panel-artist{font:11px Arial,sans-serif;color:rgba(255,255,255,.5)}
.youtube-frame{width:100%;height:200px;overflow:hidden;border-radius:13px;background:#050505;box-shadow:0 8px 25px rgba(0,0,0,.35)}
.youtube-frame iframe,#youtube-player{width:100%!important;max-width:100%;height:200px;border:0;display:block}
.music-controls{display:flex;align-items:center;justify-content:center;gap:12px;padding:13px 0 11px}
.music-btn{width:38px;height:38px;display:grid;place-items:center;flex:0 0 38px;border-radius:50%;border:1px solid rgba(255,255,255,.13);background:rgba(255,255,255,.065);color:#f7f7fa;cursor:pointer;transition:background .16s,border-color .16s,transform .16s;position:relative}
.music-btn svg{width:18px;height:18px;display:block;fill:none;stroke:currentColor;stroke-width:1.8;stroke-linecap:round;stroke-linejoin:round}
.music-btn.primary{width:44px;height:44px;flex-basis:44px;background:#f0f0f2;color:#111;border-color:#fff}
.music-btn.primary svg{width:19px;height:19px;fill:currentColor;stroke:none}
.music-btn:hover{background:rgba(255,255,255,.16);transform:translateY(-1px)}
.music-btn.primary:hover{background:#fff}
.music-btn.active{color:#fff;background:rgba(255,255,255,.2);border-color:rgba(255,255,255,.4)}
.music-btn .repeat-one{position:absolute;right:6px;top:6px;font:700 8px Arial,sans-serif}
.music-panel-bottom{display:flex;justify-content:space-between;align-items:center;gap:10px;padding-top:10px;border-top:1px solid rgba(255,255,255,.09)}
.music-track-state{font:10px Arial,sans-serif;color:rgba(255,255,255,.46);min-width:0}
.music-link,.lyrics-option{display:inline-flex;align-items:center;justify-content:center;gap:6px;font:600 11px Arial,sans-serif;color:rgba(255,255,255,.82);text-decoration:none;white-space:nowrap}
.music-link:hover,.lyrics-option:hover{color:#fff}
.lyrics-option svg,.music-link svg{width:15px;height:15px;fill:none;stroke:currentColor;stroke-width:1.8;stroke-linecap:round;stroke-linejoin:round}
.lyrics-screen{position:fixed;inset:0;z-index:1000;overflow:hidden;display:flex;flex-direction:column;min-height:100dvh;padding:clamp(18px,4vw,42px);padding-top:max(20px,env(safe-area-inset-top));padding-bottom:max(24px,env(safe-area-inset-bottom));background:#160d13;color:#f7f4f7;font-family:Arial,Helvetica,sans-serif}
.lyrics-screen[hidden]{display:none!important}
.lyrics-backdrop{position:absolute;inset:-35px;width:calc(100% + 70px);height:calc(100% + 70px);object-fit:cover;filter:blur(36px) brightness(.36) saturate(1.5);transform:scale(1.08);opacity:.75}
.lyrics-shade{position:absolute;inset:0;background:linear-gradient(180deg,rgba(8,8,12,.52),rgba(32,9,20,.3) 45%,rgba(8,8,12,.7))}
.lyrics-top,.lyrics-stage,.lyrics-bottom{position:relative;z-index:1}
.lyrics-top{display:flex;align-items:center;justify-content:space-between;gap:15px}
.lyrics-track{display:flex;align-items:center;gap:13px;min-width:0}
.lyrics-cover{width:54px;height:54px;flex:0 0 54px;border-radius:13px;object-fit:cover;box-shadow:0 8px 28px rgba(0,0,0,.3)}
.lyrics-track-copy{min-width:0;font-family:Arial,Helvetica,sans-serif}
.lyrics-track-title{font-size:15px;font-weight:700;white-space:nowrap;overflow:hidden;text-overflow:ellipsis}
.lyrics-track-artist{font-size:13px;color:rgba(255,255,255,.65);margin-top:4px}
.lyrics-close{width:39px;height:39px;flex:0 0 39px;display:grid;place-items:center;border:1px solid rgba(255,255,255,.16);border-radius:50%;background:rgba(255,255,255,.09);color:#fff;font:22px Arial,sans-serif;cursor:pointer;backdrop-filter:blur(15px)}
.lyrics-stage{flex:1;display:flex;align-items:center;justify-content:center;min-height:0;padding:25px 0;overflow:auto}
.lyrics-provider-card{width:min(420px,100%);margin:auto;text-align:center;padding:24px 20px;border:1px solid rgba(255,255,255,.12);border-radius:20px;background:rgba(8,8,12,.16);backdrop-filter:blur(12px)}
.lyrics-provider-title{font:700 clamp(20px,5vw,29px)/1.2 Arial,sans-serif;color:#fff;letter-spacing:-.03em;margin:0 0 10px}
.lyrics-provider-copy{font:13px/1.65 Arial,sans-serif;color:rgba(255,255,255,.68);margin:0 auto 18px;max-width:340px}
.lyrics-provider-link{display:inline-flex;align-items:center;gap:8px;padding:12px 16px;border:1px solid rgba(255,255,255,.22);border-radius:999px;background:rgba(255,255,255,.13);font:600 12px Arial,sans-serif;color:#fff;text-decoration:none}
.lyrics-provider-link:hover{background:rgba(255,255,255,.2)}
.lyrics-provider-link svg{width:14px;height:14px;fill:none;stroke:currentColor;stroke-width:1.8;stroke-linecap:round;stroke-linejoin:round}
.lyrics-bottom{display:flex;align-items:center;justify-content:space-between;gap:12px}
.lyrics-note{font:10px/1.5 Arial,sans-serif;color:rgba(255,255,255,.45)}




@media(prefers-reduced-motion:reduce){.music-btn,.music-island{transition:none}.social{transition:none}}
@media(max-width:600px){
 .page{width:calc(100% - 32px);padding:30px 0 48px}
 header{display:grid;grid-template-columns:auto minmax(118px,1fr) auto;align-items:center;column-gap:10px}
 .brand{gap:8px;min-width:0}
 .brand img{width:32px;height:32px;flex-basis:32px}
 .brand span{font-size:20px;white-space:nowrap}
 .music-shell{justify-self:center;width:100%;min-width:0}
 .music-island{width:100%;max-width:174px;min-width:0;padding:5px 8px}
 .music-island-art{width:29px;height:29px;flex-basis:29px}
 .header-art{justify-self:end;width:68px;height:42px;max-width:100%}
 .profile{display:flex;flex-direction:row;align-items:center;justify-content:space-between;flex-wrap:nowrap;gap:10px;margin:29px 0 30px}
 .identity{flex:0 1 auto;min-width:0;gap:10px}
 .avatar-wrap{flex:0 0 49px;width:49px;height:49px}
 .avatar{width:49px;height:49px}
 .username{font-size:clamp(17px,4.8vw,21px);white-space:nowrap}
 .userstatus{font-size:12px}
 .socials{display:flex;flex:0 0 auto;gap:clamp(8px,2.5vw,14px);padding:0}
 .social{width:22px;height:26px}
 .social svg{width:20px;height:20px}
 .intro{font-size:clamp(19px,4.7vw,24px);line-height:1.62;margin-bottom:52px;overflow-wrap:break-word}
 .section{margin-top:54px}
 .section-head{margin-bottom:22px}
 .project{gap:12px;margin-bottom:22px}
 .project-image{width:36px;height:36px;flex-basis:36px}
 .project-copy{font-size:clamp(16px,4vw,19px);line-height:1.65;overflow-wrap:anywhere}
 .project-copy a{white-space:normal;max-width:100%}
 .work{grid-template-columns:minmax(0,1fr) auto;gap:12px}
 .work-main{min-width:0;gap:12px}
 .work-icon{width:40px;height:40px;flex:0 0 40px}
 .work-title{font-size:19px}
 .work-sub{font-size:14px}
 .work-date{font-size:13px;white-space:nowrap}
 .music-panel{position:fixed;top:max(68px,calc(env(safe-area-inset-top) + 60px));left:50%;transform:translateX(-50%);width:min(310px,calc(100vw - 20px));z-index:1001}
 .lyrics-screen{padding-left:19px;padding-right:19px}
 .lyrics-cover{width:48px;height:48px;flex-basis:48px}
 .lyrics-stage{padding:16px 0}
 .lyrics-bottom{align-items:flex-end}
}
@media(max-width:380px){
 .page{width:calc(100% - 26px)}
 header{column-gap:6px;grid-template-columns:auto minmax(106px,1fr) 56px}
 .brand{gap:6px}.brand img{width:28px;height:28px;flex-basis:28px}.brand span{font-size:18px}
 .header-art{width:56px;height:35px}
 .music-island{max-width:150px;padding:5px}
 .music-island-art{width:26px;height:26px;flex-basis:26px}
 .music-island-title{font-size:10px}.music-island-artist{font-size:9px}
 .profile{gap:7px}
 .avatar-wrap{flex-basis:43px;width:43px;height:43px}.avatar{width:43px;height:43px}
 .username{font-size:17px}
 .socials{gap:7px}.social{width:20px}.social svg{width:18px;height:18px}
 .work{gap:7px}.work-date{font-size:11px}
}

/* Aether visual refresh: quieter typography, tighter hierarchy, less chrome */
:root{
 color-scheme:dark;
 --bg:#08090b;
 --text:#eceef2;
 --muted:#858b96;
 --line:rgba(255,255,255,.085);
 --font:'Space Grotesk',sans-serif;
}
*{font-family:var(--font);font-weight:400}
html,body{background:var(--bg);color:var(--text)}
body{font-size:15px;letter-spacing:-.015em}
.page{width:min(100% - 44px,720px);padding:30px 0 44px}
header{
 min-height:54px;padding:0 0 15px;
 border-bottom:1px solid var(--line);
 grid-template-columns:1fr auto 1fr;
}
.brand{gap:9px}.brand img{width:29px;height:29px;flex-basis:29px;border-radius:8px}
.brand span{font-size:17px;letter-spacing:-.04em}
.header-art{width:76px;height:38px;border:1px solid var(--line);opacity:.9}
.music-island{width:166px;padding:5px 8px;background:rgba(255,255,255,.035);border-color:var(--line);box-shadow:none;backdrop-filter:blur(16px)}
.music-island-art{width:28px;height:28px;flex-basis:28px;border-radius:7px}
.profile{margin:48px 0 25px;gap:20px}
.avatar-wrap,.avatar{width:48px;height:48px;flex-basis:48px}
.avatar{border:1px solid var(--line)}
.presence{width:11px;height:11px}
.username{font-size:18px;letter-spacing:-.04em}
.userstatus{font-size:12px;color:var(--muted);margin-top:3px}
.socials{gap:13px}
.social{width:23px;height:25px;opacity:.65}
.social:hover{opacity:1;transform:translateY(-1px)}
.social svg{width:19px;height:19px}
.intro{
 max-width:640px;margin:0 0 54px;color:#b9bec8;
 font-size:clamp(19px,3vw,23px);line-height:1.48;
 letter-spacing:-.045em;
}
.section{margin-top:48px}
.section-head{margin-bottom:17px}
.section-title{font-size:12px;text-transform:uppercase;letter-spacing:.13em;color:#858b96}
.section-link{font-size:12px;color:#9298a3}
.project{
 align-items:center;gap:14px;margin:0;padding:15px 0;
 border-top:1px solid var(--line);
}
.project:last-child{border-bottom:1px solid var(--line)}
.project-image{
 width:34px;height:34px;flex-basis:34px;padding:3px;
 border:1px solid var(--line);border-radius:9px;background:#101216;
}
.project-copy{font-size:14px;line-height:1.55;color:#aeb4bf}
.project-copy a{
 display:inline-flex;align-items:center;gap:5px;padding:0;
 border:0;border-radius:0;background:transparent;color:#f0f2f6;
 font-weight:600;white-space:nowrap;
}
.project-copy a:hover{color:#fff;text-decoration:underline;text-underline-offset:4px}
.project-copy a img{width:15px;height:15px}
.work{padding:13px 0;border-top:1px solid var(--line);border-bottom:1px solid var(--line)}
.work-main{gap:12px}
.work-icon{width:34px;height:34px;border-radius:8px}
.work-title{font-size:14px;font-weight:600}
.work-sub{font-size:12px;color:var(--muted);margin-top:2px}
.work-date{font-size:11px;color:#737985}
footer{margin-top:52px;padding-top:14px;border-color:var(--line);font-size:11px;color:#666d78}
#snow{opacity:.48}
.music-panel{box-shadow:0 18px 55px rgba(0,0,0,.55);border-color:rgba(255,255,255,.12)}
@media(max-width:600px){
 .page{width:calc(100% - 36px);padding:22px 0 36px}
 header{grid-template-columns:auto minmax(105px,1fr) auto;column-gap:8px}
 .brand img{width:27px;height:27px;flex-basis:27px}
 .brand span{font-size:16px}
 .header-art{width:58px;height:34px}
 .music-island{max-width:158px;width:100%}
 .profile{margin:36px 0 22px;gap:8px}
 .avatar-wrap,.avatar{width:43px;height:43px;flex-basis:43px}
 .username{font-size:16px}
 .userstatus{font-size:11px}
 .socials{gap:9px}
 .social{width:20px}
 .social svg{width:18px;height:18px}
 .intro{font-size:20px;line-height:1.5;margin-bottom:43px}
 .section{margin-top:40px}
 .section-head{margin-bottom:13px}
 .project{gap:11px;padding:13px 0}
 .project-copy{font-size:13px;line-height:1.55}
 .work{gap:8px}
 .work-date{font-size:10px}
}
@media(max-width:380px){
 .page{width:calc(100% - 28px)}
 header{grid-template-columns:auto minmax(92px,1fr) 50px;column-gap:6px}
 .brand{gap:6px}.brand span{font-size:15px}
 .header-art{width:50px;height:31px}
 .music-island{max-width:142px;padding:4px 6px}
 .music-island-title{font-size:10px}
 .music-island-artist{font-size:9px}
 .socials{gap:6px}
}


/* Roomier desktop layout: wider canvas, clearer spacing, larger readable type */
@media (min-width: 701px) {
  .page {
    width: min(calc(100% - 96px), 1080px);
    padding: 48px 0 68px;
  }
  header {
    min-height: 66px;
    padding-bottom: 20px;
    column-gap: 24px;
  }
  .brand { gap: 12px; }
  .brand img { width: 36px; height: 36px; flex-basis: 36px; }
  .brand span { font-size: 20px; }
  .header-art { width: 92px; height: 46px; }
  .music-island { width: 190px; padding: 7px 10px; }
  .music-island-art { width: 32px; height: 32px; flex-basis: 32px; }
  .profile {
    margin: 64px 0 38px;
    gap: 32px;
  }
  .avatar-wrap, .avatar {
    width: 58px;
    height: 58px;
    flex-basis: 58px;
  }
  .username { font-size: 21px; }
  .userstatus { font-size: 13px; }
  .socials { gap: 18px; }
  .social { width: 27px; height: 30px; }
  .social svg { width: 22px; height: 22px; }
  .intro {
    max-width: 850px;
    margin-bottom: 76px;
    font-size: clamp(23px, 2.35vw, 29px);
    line-height: 1.62;
    letter-spacing: -.04em;
  }
  .section { margin-top: 66px; }
  .section-head { margin-bottom: 23px; }
  .section-title { font-size: 13px; }
  .section-link { font-size: 13px; }
  .project {
    gap: 18px;
    padding: 19px 0;
  }
  .project-image {
    width: 42px;
    height: 42px;
    flex-basis: 42px;
    border-radius: 11px;
  }
  .project-copy {
    max-width: 920px;
    font-size: 16px;
    line-height: 1.75;
  }
  .project-copy a img { width: 17px; height: 17px; }
  .work {
    max-width: 980px;
    padding: 18px 0;
  }
  .work-icon { width: 42px; height: 42px; }
  .work-title { font-size: 16px; }
  .work-sub { font-size: 13px; }
  .work-date { font-size: 12px; }
  footer {
    margin-top: 72px;
    padding-top: 19px;
    font-size: 12px;
  }
}
@media (min-width: 701px) and (max-width: 900px) {
  .page { width: min(calc(100% - 64px), 820px); }
}


/* Mobile-first spacing correction: use the screen width instead of squeezing columns */
@media (max-width: 700px) {
  .page {
    width: calc(100% - 32px);
    max-width: 560px;
    padding: 24px 0 48px;
  }
  header {
    display: grid;
    grid-template-columns: 1fr auto;
    grid-template-areas:
      "brand art"
      "music music";
    row-gap: 16px;
    column-gap: 12px;
    padding-bottom: 18px;
    min-height: 0;
  }
  .brand { grid-area: brand; gap: 9px; }
  .brand img { width: 31px; height: 31px; flex-basis: 31px; }
  .brand span { font-size: 18px; }
  .header-art {
    grid-area: art;
    width: 66px;
    height: 40px;
  }
  .music-shell {
    grid-area: music;
    justify-self: stretch;
    width: 100%;
  }
  .music-island {
    width: 100%;
    max-width: none;
    min-height: 44px;
    padding: 7px 10px;
  }
  .music-island-art { width: 30px; height: 30px; flex-basis: 30px; }
  .profile {
    display: flex;
    flex-wrap: wrap;
    align-items: center;
    justify-content: space-between;
    gap: 14px 18px;
    margin: 38px 0 32px;
  }
  .identity { flex: 1 1 190px; min-width: 0; gap: 12px; }
  .avatar-wrap, .avatar { width: 50px; height: 50px; flex-basis: 50px; }
  .username { font-size: 18px; }
  .userstatus { font-size: 12px; }
  .socials {
    flex: 1 1 100%;
    justify-content: flex-start;
    gap: 20px;
    padding-left: 2px;
  }
  .social { width: 25px; height: 28px; }
  .social svg { width: 21px; height: 21px; }
  .intro {
    max-width: none;
    margin: 0 0 54px;
    font-size: clamp(20px, 5.2vw, 24px);
    line-height: 1.58;
    letter-spacing: -.035em;
  }
  .section { margin-top: 50px; }
  .section-head { gap: 12px; margin-bottom: 18px; }
  .section-title { font-size: 13px; }
  .section-link { font-size: 12px; }
  .project {
    align-items: flex-start;
    gap: 14px;
    padding: 17px 0;
  }
  .project-image { width: 40px; height: 40px; flex-basis: 40px; }
  .project-copy {
    flex: 1;
    min-width: 0;
    font-size: 15px;
    line-height: 1.7;
    overflow-wrap: break-word;
  }
  .project-copy a { white-space: normal; }
  .work {
    grid-template-columns: minmax(0, 1fr) auto;
    gap: 14px;
    padding: 17px 0;
  }
  .work-main { min-width: 0; gap: 13px; }
  .work-icon { width: 40px; height: 40px; flex-basis: 40px; }
  .work-title { font-size: 15px; }
  .work-sub { font-size: 12px; line-height: 1.5; }
  .work-date { font-size: 11px; }
  footer { margin-top: 58px; padding-top: 17px; font-size: 11px; }
}
@media (max-width: 380px) {
  .page { width: calc(100% - 28px); }
  .profile { gap: 13px; }
  .socials { gap: 17px; }
  .intro { font-size: 19px; }
  .project-copy { font-size: 14px; }
  .work-date { font-size: 10px; }
}


/* Live synchronized lyrics */
.lyrics-stage{display:block;position:relative;flex:1;min-height:0;overflow-y:auto;overscroll-behavior:contain;scrollbar-width:none;padding:clamp(34px,8vh,90px) 0}
.lyrics-stage::-webkit-scrollbar{display:none}
.lyrics-lines{width:min(850px,100%);margin:0 auto;display:flex;flex-direction:column;align-items:flex-start;gap:22px;padding:20vh 0;}
.lyric-line{width:100%;border:0;background:none;padding:0;text-align:left;color:rgba(255,255,255,.3);font:600 clamp(23px,4.8vw,48px)/1.22 Arial,sans-serif;letter-spacing:-.045em;transition:color .22s,opacity .22s,transform .22s;opacity:.7;transform:scale(.985);transform-origin:left center;}
.lyric-line.active{color:#fff;opacity:1;transform:scale(1)}
.lyrics-loading,.lyrics-empty{position:absolute;left:50%;top:50%;transform:translate(-50%,-50%);width:min(440px,100%);text-align:center;font:13px/1.6 Arial,sans-serif;color:rgba(255,255,255,.7)}
.lyrics-empty-title{font:700 21px Arial,sans-serif;color:#fff;margin-bottom:10px}
.lyrics-empty-copy{font:13px/1.6 Arial,sans-serif;color:rgba(255,255,255,.65);margin-bottom:18px}
.lyrics-retry{padding:10px 15px;border:1px solid rgba(255,255,255,.25);border-radius:999px;background:rgba(255,255,255,.1);color:#fff;font:600 12px Arial,sans-serif;cursor:pointer}
.lyrics-stage.loading .lyrics-lines,.lyrics-stage.empty .lyrics-lines{display:none}
@media(max-width:600px){.lyrics-lines{gap:20px;padding:17vh 0}.lyric-line{font-size:clamp(24px,7vw,36px)}.lyrics-stage{padding-top:14px;padding-bottom:14px}}


/* Clean workstation details: brand color, no editorial labels */
.workstation-specs-kicker,.workstation-brand-row,.workstation-brand-caption{display:none!important}
.workstation-spec-content{justify-content:center}
.workstation-specs h3{margin-bottom:10px;font-size:clamp(34px,4vw,48px);letter-spacing:-.065em}
.workstation-specs p{margin-bottom:22px;font-size:14px;color:rgba(232,237,247,.72)}
.workstation-spec-grid{gap:10px}
.workstation-spec-grid>.spec-item{display:flex;align-items:center;gap:12px;min-height:82px;padding:13px;border-radius:18px;background:linear-gradient(145deg,rgba(255,255,255,.105),rgba(255,255,255,.035));border:1px solid rgba(255,255,255,.13);box-shadow:inset 0 1px rgba(255,255,255,.1),0 8px 24px rgba(0,0,0,.12)}
.spec-item>div{min-width:0}
.workstation-spec-grid .spec-item small{margin:0 0 7px;font-size:8px;letter-spacing:.14em;color:rgba(225,232,244,.52)}
.workstation-spec-grid .spec-item strong{font-size:13px;line-height:1.35}
.spec-icon{width:35px;height:35px;flex:0 0 35px;display:grid;place-items:center;border-radius:11px;font:700 16px/1 Arial,sans-serif}
.spec-icon svg{width:20px;height:20px;fill:none;stroke:currentColor;stroke-width:1.7;stroke-linecap:round;stroke-linejoin:round}.spec-icon img{display:block;width:21px;height:21px;object-fit:contain;filter:brightness(0) invert(1)}
.intel-mark{background:#0071c5;color:#fff;border-radius:10px}
.ram-mark{background:rgba(155,116,255,.18);color:#b89aff;border:1px solid rgba(176,145,255,.28)}
.drive-mark{background:rgba(38,190,151,.15);color:#42d6ad;border:1px solid rgba(64,220,176,.25)}
.windows-mark{background:#087de1;color:white;border-radius:9px}
.hp-mark{background:#e8edf5;color:#0877bd;border-radius:50%}.hp-mark img{filter:none}
.workstation-modal-visual:after{content:none!important;display:none!important}
.workstation-caption{font-size:10px;letter-spacing:.13em}
@media(max-width:600px){.workstation-spec-content{padding:22px 17px 18px}.workstation-specs h3{font-size:30px;max-width:none}.workstation-spec-grid>.spec-item{min-height:67px;padding:10px}.spec-icon{width:30px;height:30px;flex-basis:30px}.workstation-spec-grid .spec-item strong{font-size:11px}}

/* Refined workstation showcase — proper layered liquid glass */
.workstation-section{margin-top:76px}
.workstation-frame{position:relative;isolation:isolate;width:100%;height:clamp(430px,54vw,610px);overflow:hidden;border:1px solid rgba(255,255,255,.115);border-radius:28px;background:radial-gradient(ellipse at 50% 42%,rgba(63,76,101,.22) 0%,rgba(19,23,32,.75) 38%,#090b10 78%);box-shadow:0 26px 90px rgba(0,0,0,.34),inset 0 1px rgba(255,255,255,.06);contain:layout paint}
.workstation-frame:before{content:"";position:absolute;inset:0;z-index:0;pointer-events:none;background:radial-gradient(ellipse at 50% 105%,rgba(133,116,255,.12),transparent 55%),linear-gradient(115deg,rgba(255,255,255,.035),transparent 30%,rgba(255,255,255,.018) 68%,transparent)}
#pavilion-webgl{position:relative;z-index:1;display:block;width:100%;height:100%;touch-action:pan-y;cursor:grab;outline:0}
#pavilion-webgl:active{cursor:grabbing}
.workstation-fallback{display:none;position:absolute;z-index:2;inset:0;place-items:center;color:#aeb4c0;font:12px ui-monospace,monospace}
.workstation-explore{position:absolute;right:22px;top:22px;z-index:4;display:inline-flex;align-items:center;gap:11px;padding:12px 17px;border:1px solid rgba(255,255,255,.2);border-radius:999px;background:linear-gradient(145deg,rgba(255,255,255,.13),rgba(255,255,255,.035));box-shadow:inset 0 1px rgba(255,255,255,.18),0 8px 28px rgba(0,0,0,.22);backdrop-filter:blur(26px) saturate(180%);-webkit-backdrop-filter:blur(26px) saturate(180%);color:#f3f4f8;font:10px ui-monospace,monospace;letter-spacing:.13em;cursor:pointer;transition:background .2s,border-color .2s,transform .2s}
.workstation-explore:hover{background:linear-gradient(145deg,rgba(255,255,255,.2),rgba(170,155,255,.08));border-color:rgba(198,188,255,.48);transform:translateY(-2px)}
.workstation-explore svg{width:14px;height:14px;stroke:#c6bbff;fill:none;stroke-width:1.7;stroke-linecap:round;stroke-linejoin:round}
.workstation-caption{position:absolute;z-index:2;left:22px;right:22px;bottom:18px;display:flex;justify-content:space-between;gap:12px;pointer-events:none;font:10px/1.5 ui-monospace,monospace;letter-spacing:.06em;color:rgba(229,233,244,.62);text-shadow:0 1px 12px #000}
.workstation-specs{position:fixed;z-index:2000;inset:0;display:grid;place-items:center;padding:clamp(12px,3vw,42px);overflow:hidden;background:rgba(4,6,11,.55);backdrop-filter:blur(26px) saturate(125%);-webkit-backdrop-filter:blur(26px) saturate(125%);color:#f1f3f8;animation:workstationBackdrop .34s ease both}
.workstation-specs[hidden]{display:none!important}
@keyframes workstationBackdrop{from{opacity:0}to{opacity:1}}
.workstation-specs:before{content:"";position:absolute;inset:0;pointer-events:none;background:radial-gradient(ellipse at 16% 18%,rgba(160,149,255,.14),transparent 38%),radial-gradient(ellipse at 85% 80%,rgba(111,167,255,.1),transparent 40%)}
.workstation-glass{position:relative;z-index:1;width:min(1240px,100%);height:min(780px,calc(100dvh - 2 * clamp(12px,3vw,42px)));min-height:0;display:grid;grid-template-columns:minmax(0,1.12fr) minmax(0,.88fr);overflow:hidden;border:1px solid rgba(255,255,255,.2);border-radius:32px;background:linear-gradient(135deg,rgba(255,255,255,.14) 0%,rgba(255,255,255,.055) 22%,rgba(23,27,37,.68) 50%,rgba(12,15,22,.82) 100%);box-shadow:0 40px 130px rgba(0,0,0,.66),inset 0 1px rgba(255,255,255,.24),inset 0 -1px rgba(255,255,255,.035);backdrop-filter:blur(44px) saturate(165%);-webkit-backdrop-filter:blur(44px) saturate(165%);animation:workstationGlassIn .48s cubic-bezier(.2,.8,.2,1) both}
.workstation-glass:before{content:"";position:absolute;inset:1px 1px auto;height:42%;border-radius:31px 31px 50% 50%;pointer-events:none;background:linear-gradient(180deg,rgba(255,255,255,.095),transparent);opacity:.58}
@keyframes workstationGlassIn{from{opacity:0;transform:translateY(14px) scale(.985)}to{opacity:1;transform:translateY(0) scale(1)}}
.workstation-modal-visual{position:relative;min-width:0;min-height:0;overflow:hidden;background:radial-gradient(ellipse at 48% 48%,rgba(100,115,150,.18),transparent 53%),linear-gradient(145deg,rgba(255,255,255,.045),rgba(6,8,13,.06));border-right:1px solid rgba(255,255,255,.1)}
.workstation-modal-visual:before{content:"";position:absolute;inset:12px;border:1px solid rgba(255,255,255,.055);border-radius:25px;pointer-events:none;z-index:1}
.workstation-modal-visual:after{content:"HP PAVILION  /  MODIFIED WORKSTATION";position:absolute;left:28px;bottom:25px;color:rgba(232,236,246,.42);font:9px ui-monospace,monospace;letter-spacing:.18em;pointer-events:none;z-index:2}
.workstation-modal-visual #pavilion-webgl{position:absolute;inset:0;width:100%;height:100%;touch-action:pan-y}
.workstation-spec-content{position:relative;z-index:2;min-width:0;min-height:0;overflow:auto;padding:clamp(30px,4vw,56px);display:flex;flex-direction:column;justify-content:center}
.workstation-specs-close{position:absolute;right:24px;top:23px;width:40px;height:40px;display:grid;place-items:center;border:1px solid rgba(255,255,255,.2);border-radius:50%;background:linear-gradient(145deg,rgba(255,255,255,.16),rgba(255,255,255,.045));box-shadow:inset 0 1px rgba(255,255,255,.2),0 8px 24px rgba(0,0,0,.2);backdrop-filter:blur(20px);-webkit-backdrop-filter:blur(20px);color:white;font:23px/1 Arial,sans-serif;cursor:pointer;transition:background .2s,transform .25s}
.workstation-specs-close:hover{background:rgba(255,255,255,.2);transform:rotate(90deg)}
.workstation-specs-kicker{margin:0 58px 22px 0;color:#beb2ff;font:9px ui-monospace,monospace;letter-spacing:.21em;text-transform:uppercase}
.workstation-specs h3{margin:0 0 16px;font-size:clamp(32px,4vw,52px);line-height:.99;letter-spacing:-.07em;font-weight:500}
.workstation-specs p{max-width:430px;margin:0 0 28px;color:rgba(225,230,240,.68);font-size:14px;line-height:1.7}
.workstation-spec-grid{display:grid;grid-template-columns:1fr 1fr;gap:9px}
.workstation-spec-grid>div{min-height:88px;padding:15px 15px 14px;border:1px solid rgba(255,255,255,.115);border-radius:17px;background:linear-gradient(145deg,rgba(255,255,255,.095),rgba(255,255,255,.025));box-shadow:inset 0 1px rgba(255,255,255,.09),0 7px 22px rgba(0,0,0,.12);backdrop-filter:blur(16px);-webkit-backdrop-filter:blur(16px);transition:background .22s,border-color .22s,transform .22s}
.workstation-spec-grid>div:hover{background:linear-gradient(145deg,rgba(255,255,255,.15),rgba(255,255,255,.045));border-color:rgba(195,184,255,.3);transform:translateY(-2px)}
.workstation-spec-grid small{display:block;margin-bottom:10px;color:rgba(210,216,230,.48);font:8px ui-monospace,monospace;letter-spacing:.16em}
.workstation-spec-grid strong{font-size:13px;line-height:1.35;font-weight:500;color:#f1f3f7}
.workstation-brand-row{display:flex;align-items:center;gap:19px;margin-top:24px;padding-top:19px;border-top:1px solid rgba(255,255,255,.1)}
.workstation-brand-row img{display:block;width:auto;height:20px;max-width:58px;object-fit:contain;opacity:.76;filter:grayscale(1) brightness(2.2)}
.workstation-brand-row img[alt="Windows 11"]{filter:none;opacity:.88}
.workstation-brand-caption{margin-left:auto;color:rgba(222,227,238,.4);font:8px ui-monospace,monospace;letter-spacing:.12em;text-align:right}
@media(max-width:760px){
 .workstation-section{margin-top:56px}
 .workstation-frame{height:clamp(390px,112vw,500px);border-radius:22px}
 .workstation-explore{right:13px;top:13px;padding:11px 14px;font-size:9px}
 .workstation-caption{left:15px;right:15px;bottom:14px;display:grid;gap:4px;font-size:9px}
 .workstation-specs{padding:10px}
 .workstation-glass{height:min(790px,calc(100dvh - 20px));grid-template-columns:1fr;grid-template-rows:minmax(190px,34dvh) minmax(0,1fr);border-radius:27px}
 .workstation-modal-visual{min-height:0;border-right:0;border-bottom:1px solid rgba(255,255,255,.1)}
 .workstation-modal-visual:before{inset:7px;border-radius:20px}
 .workstation-modal-visual:after{left:16px;bottom:12px;font-size:7px}
 .workstation-spec-content{padding:22px 17px 18px;justify-content:flex-start}
 .workstation-specs-close{right:15px;top:14px;width:35px;height:35px}
 .workstation-specs-kicker{margin:0 48px 11px 0;font-size:8px}
 .workstation-specs h3{font-size:clamp(27px,7vw,35px);margin-bottom:9px;max-width:80%}
 .workstation-specs p{font-size:12px;line-height:1.5;margin-bottom:15px}
 .workstation-spec-grid{gap:7px}
 .workstation-spec-grid>div{min-height:65px;padding:10px 11px;border-radius:13px}
 .workstation-spec-grid small{font-size:7px;margin-bottom:7px}
 .workstation-spec-grid strong{font-size:11px}
 .workstation-brand-row{gap:13px;margin-top:15px;padding-top:13px}
 .workstation-brand-row img{height:16px;max-width:45px}
 .workstation-brand-caption{font-size:7px}
}
@media(max-width:390px){
 .workstation-glass{grid-template-rows:minmax(166px,28dvh) minmax(0,1fr)}
 .workstation-spec-content{padding:18px 13px 15px}
 .workstation-specs h3{font-size:26px}
 .workstation-specs p{font-size:11px;margin-bottom:12px}
 .workstation-spec-grid{gap:6px}
 .workstation-spec-grid>div{min-height:61px;padding:9px}
 .workstation-spec-grid strong{font-size:10px}
}
@media(prefers-reduced-motion:reduce){.workstation-glass,.workstation-specs{animation:none}.workstation-explore,.workstation-spec-grid>div,.workstation-specs-close{transition:none}}
</style>
</head>
<body>
<canvas id="snow" aria-hidden="true"></canvas>
<main class="page">
<header>
<a class="brand" href="/" aria-label="Aether home"><img src="/assets/aether-icon.webp" alt="Aether icon" width="36" height="36"><span>Aether</span></a>
<div class="music-shell" id="music-shell">
<button class="music-island" id="music-island" type="button" aria-label="Open music controls" aria-expanded="false" aria-controls="music-panel"><img class="music-island-art" id="music-island-art" src="https://i.ytimg.com/vi/H-GBVPldA6U/hqdefault.jpg" alt="" width="32" height="32"><span class="music-island-copy"><span class="music-island-title" id="music-island-title">ski slopes</span><span class="music-island-artist" id="music-island-artist">Lex Armani</span></span></button>
<div class="music-panel" id="music-panel" hidden>
<div class="music-panel-head"><span class="music-panel-track"><span id="music-panel-title">ski slopes</span><span class="music-panel-artist" id="music-panel-artist">Lex Armani</span></span></div>
<div class="youtube-frame"><div id="youtube-player"></div></div>
<div class="music-controls">
<button class="music-btn" id="music-shuffle" type="button" aria-label="Shuffle" title="Shuffle"><svg viewBox="0 0 24 24"><path d="M16 3h5v5M4 20 21 3M16 16l5 5v-5M4 4l5 5"/></svg></button>
<button class="music-btn" id="music-previous" type="button" aria-label="Previous track" title="Previous"><svg viewBox="0 0 24 24"><path d="M6 5v14M19 6l-10 6 10 6z"/></svg></button>
<button class="music-btn primary" id="music-play" type="button" aria-label="Play" title="Play"><svg viewBox="0 0 24 24"><path d="M7 4.8v14.4L19 12z"/></svg></button>
<button class="music-btn" id="music-next" type="button" aria-label="Next track" title="Next"><svg viewBox="0 0 24 24"><path d="M18 5v14M5 6l10 6-10 6z"/></svg></button>
<button class="music-btn" id="music-repeat" type="button" aria-label="Repeat off" title="Repeat"><svg viewBox="0 0 24 24"><path d="m17 2 4 4-4 4M3 11V9a3 3 0 0 1 3-3h15M7 22l-4-4 4-4M21 13v2a3 3 0 0 1-3 3H3"/></svg><span class="repeat-one" id="repeat-one" hidden>1</span></button>
</div>
<div class="music-panel-bottom">
<span class="music-track-state" id="music-state">Ready · tap play</span>
<a class="lyrics-option" href="#" id="lyrics-open"><svg viewBox="0 0 24 24"><path d="M9 18V5l12-2v13M9 18c0 1.1-1.3 2-3 2s-3-.9-3-2 1.3-2 3-2 3 .9 3 2Zm12-2c0 1.1-1.3 2-3 2s-3-.9-3-2 1.3-2 3-2 3 .9 3 2ZM9 8l12-2"/></svg>Lyrics</a>
<a class="music-link" id="youtube-music-link" href="https://music.youtube.com/watch?v=H-GBVPldA6U" target="_blank" rel="noopener noreferrer">YouTube Music ↗</a>
</div>
</div>
</div>
<img class="header-art" src="/assets/header-art.webp" alt="" width="112" height="54">
</header>
<section class="profile" aria-label="Discord profile">
<div class="identity">
<div class="avatar-wrap"><img class="avatar" id="discord-avatar" src="https://cdn.discordapp.com/embed/avatars/0.png" alt="Discord avatar" width="58" height="58"><span class="presence" id="presence-dot"></span></div>
<div><div class="username" id="discord-name">Loading profile…</div><div class="userstatus" id="discord-status">Connecting to Discord</div></div>
</div>
<nav class="socials" aria-label="Social links">
<a class="social" href="https://github.com/dontcare-dev" aria-label="GitHub" title="GitHub"><svg viewBox="0 0 24 24" fill="#f0f0f0"><path d="M12 .9a11.1 11.1 0 0 0-3.51 21.63c.56.1.76-.24.76-.54v-2.1c-3.1.67-3.76-1.31-3.76-1.31-.5-1.28-1.24-1.62-1.24-1.62-1.02-.7.08-.69.08-.69 1.12.08 1.7 1.15 1.7 1.15 1 1.7 2.61 1.2 3.25.92.1-.72.39-1.2.71-1.48-2.48-.28-5.09-1.24-5.09-5.53 0-1.22.44-2.22 1.15-3-.12-.28-.5-1.42.11-2.96 0 0 .94-.3 3.05 1.15a10.6 10.6 0 0 1 5.55 0c2.11-1.45 3.05-1.15 3.05-1.15.61 1.54.23 2.68.11 2.96.72.78 1.15 1.78 1.15 3 0 4.3-2.61 5.25-5.1 5.52.4.35.76 1.03.76 2.08v3.06c0 .3.2.65.77.54A11.1 11.1 0 0 0 12 .9Z"/></svg></a>
<a class="social" href="https://discord.com/users/1516912322512158875" aria-label="Discord" title="Discord"><svg viewBox="0 0 24 24" fill="#5865F2"><path d="M19.73 5.1A18.3 18.3 0 0 0 15.2 3.7l-.56 1.14a16.8 16.8 0 0 0-5.27 0L8.8 3.7a18.3 18.3 0 0 0-4.53 1.4C1.4 9.35.62 13.8 1.01 18.18a18.4 18.4 0 0 0 5.55 2.8l1.2-1.96a12 12 0 0 1-1.9-.92l.47-.37a13.1 13.1 0 0 0 11.34 0l.47.37c-.61.36-1.25.67-1.9.92l1.2 1.96a18.4 18.4 0 0 0 5.55-2.8c.47-5.08-.8-9.49-3.26-13.08ZM8.55 14.9c-1.08 0-1.97-.99-1.97-2.2s.87-2.2 1.97-2.2 1.99.99 1.97 2.2c0 1.21-.87 2.2-1.97 2.2Zm6.9 0c-1.08 0-1.97-.99-1.97-2.2s.87-2.2 1.97-2.2 1.99.99 1.97 2.2c0 1.21-.87 2.2-1.97 2.2Z"/></svg></a>
<a class="social" href="mailto:hello@aether.dev" aria-label="Email" title="Email"><svg viewBox="0 0 24 24" fill="none" stroke="#e8e8e8" stroke-width="1.8" stroke-linecap="round" stroke-linejoin="round"><rect x="3" y="5" width="18" height="14" rx="2"/><path d="m4 7 8 6 8-6"/></svg></a>
<a class="social" href="https://www.instagram.com/deathyyyyynya/" aria-label="Instagram" title="Instagram"><svg viewBox="0 0 24 24"><defs><linearGradient id="ig" x1="0" y1="1" x2="1" y2="0"><stop stop-color="#ffb347"/><stop offset=".5" stop-color="#f04476"/><stop offset="1" stop-color="#9b5de5"/></linearGradient></defs><rect x="3" y="3" width="18" height="18" rx="5" fill="none" stroke="url(#ig)" stroke-width="2.2"/><circle cx="12" cy="12" r="4" fill="none" stroke="#f15b86" stroke-width="2"/><circle cx="17.5" cy="6.7" r="1.2" fill="#ffb347"/></svg></a>
</nav>
</section>
<p class="intro">I build software, tools and systems — from desktop applications to the small details that make everyday technology work better. This is where I keep the things I make.</p>
<section class="section workstation-section" id="workstation">
<div class="section-head"><h2 class="section-title">What I work with</h2><span class="section-link">My setup ↗</span></div>
<div class="workstation-frame" id="workstation-frame">
<canvas id="pavilion-webgl" aria-label="Interactive silver HP Pavilion laptop model"></canvas>
<div class="workstation-fallback" id="workstation-fallback">3D preview unavailable on this browser.</div>
<button class="workstation-explore" id="workstation-explore" type="button">View specs <svg viewBox="0 0 24 24" aria-hidden="true"><path d="M5 12h14M13 5l7 7-7 7"/></svg></button>
<div class="workstation-specs" id="workstation-specs" role="dialog" aria-modal="true" aria-label="HP Pavilion workstation details" hidden>
<div class="workstation-glass">
<div class="workstation-modal-visual" id="workstation-modal-visual"></div>
<div class="workstation-spec-content">
<button class="workstation-specs-close" id="workstation-specs-close" type="button" aria-label="Close specifications">×</button>
<h3>HP Pavilion</h3>
<p>My everyday laptop for development.</p>
<div class="workstation-spec-grid">
<div class="spec-item"><span class="spec-icon intel-mark"><img src="https://cdn.jsdelivr.net/npm/simple-icons@v13/icons/intel.svg" alt="Intel" loading="lazy"></span><div><small>PROCESSOR</small><strong>Intel Core i3-10110U</strong></div></div>
<div class="spec-item"><span class="spec-icon ram-mark"><svg viewBox="0 0 24 24" aria-hidden="true"><rect x="3" y="6" width="18" height="11" rx="2"/><path d="M7 9h2v4H7zm4 0h2v4h-2zm4 0h2v4h-2zM6 17v2m4-2v2m4-2v2m4-2v2"/></svg></span><div><small>MEMORY</small><strong>20 GB DDR4</strong></div></div>
<div class="spec-item"><span class="spec-icon drive-mark"><svg viewBox="0 0 24 24" aria-hidden="true"><rect x="3" y="4" width="18" height="16" rx="3"/><path d="M7 8h10M7 12h6m4 4h.01"/></svg></span><div><small>SSD</small><strong>1 TB SSD</strong></div></div>
<div class="spec-item"><span class="spec-icon windows-mark"><img src="https://cdn.jsdelivr.net/npm/simple-icons@v13/icons/windows11.svg" alt="Windows 11" loading="lazy"></span><div><small>OS</small><strong>Windows 11</strong></div></div>
<div class="spec-item"><span class="spec-icon intel-mark">i</span><div><small>GRAPHICS</small><strong>Intel UHD Graphics</strong></div></div>
<div class="spec-item"><span class="spec-icon hp-mark"><img src="https://cdn.jsdelivr.net/npm/simple-icons@v13/icons/hp.svg" alt="HP" loading="lazy"></span><div><small>LAPTOP</small><strong>HP Pavilion</strong></div></div>
</div>

</div>
</div>
</div>
<div class="workstation-caption"><span>HP Pavilion</span><span>Drag to rotate</span></div>
</div>
</section>
<section class="section" id="projects">
<div class="section-head"><h2 class="section-title">Things I’ve made</h2><a class="section-link" href="https://github.com/dontcare-dev?tab=repositories">All projects ↗</a></div>
<div class="project"><img class="project-image" src="/assets/enhanced.webp" alt="Enhanced app icon" width="38" height="38"><div class="project-copy">I wanted one place for my development tools, so I built <a href="https://github.com/dontcare-dev/Enhanced"><img src="/assets/enhanced.webp" alt="">Enhanced</a> — a developer workstation for coding and media tools.</div></div>
<div class="project"><img class="project-image" src="/assets/study.webp" alt="Study app icon" width="38" height="38"><div class="project-copy">I’m working on <a href="#"><img src="/assets/study.webp" alt="">Study</a>, a revision app that turns learning material into interactive practice.</div></div>
</section>
<section class="section" id="work"><div class="section-head"><h2 class="section-title">Work</h2></div><div class="work"><div class="work-main"><img class="work-icon" src="/assets/aether-icon.webp" alt="Aether icon" width="42" height="42"><div><div class="work-title">Aether</div><div class="work-sub">Building software and technology</div></div></div><div class="work-date">Ongoing</div></div></section>
<footer>© 2026 431tf</footer>
</main>


<div class="lyrics-screen" id="lyrics-screen" hidden aria-label="Lyrics">
<img class="lyrics-backdrop" id="lyrics-backdrop" src="https://i.ytimg.com/vi/H-GBVPldA6U/hqdefault.jpg" alt="">
<div class="lyrics-shade" aria-hidden="true"></div>
<div class="lyrics-top">
<div class="lyrics-track">
<img class="lyrics-cover" id="lyrics-cover" src="https://i.ytimg.com/vi/H-GBVPldA6U/hqdefault.jpg" alt="">
<div class="lyrics-track-copy"><div class="lyrics-track-title" id="lyrics-title">ski slopes</div><div class="lyrics-track-artist" id="lyrics-artist">Lex Armani</div></div>
</div>
<button class="lyrics-close" id="lyrics-close" type="button" aria-label="Close lyrics">×</button>
</div>
<div class="lyrics-stage" id="lyrics-stage">
<div class="lyrics-loading" id="lyrics-loading">Finding synchronized lyrics…</div>
<div class="lyrics-lines" id="lyrics-lines" aria-live="polite"></div>
<div class="lyrics-empty" id="lyrics-empty" hidden>
<div class="lyrics-empty-title">Synced lyrics unavailable</div>
<div class="lyrics-empty-copy">This track may not have a timed lyric match yet. Try again in a moment.</div>
<button class="lyrics-retry" id="lyrics-retry" type="button">Retry lyrics</button>
</div>
</div>
<div class="lyrics-bottom"><span class="lyrics-note" id="lyrics-status">Lyrics powered by LRCLIB</span><span class="lyrics-note">Synced to playback</span></div>
</div>

<script>
history.replaceState(null,"",location.pathname+location.hash);
const DISCORD_ID="1516912322512158875";
const avatar=document.getElementById("discord-avatar"),nameEl=document.getElementById("discord-name"),statusEl=document.getElementById("discord-status"),dot=document.getElementById("presence-dot");
let socket=null,heartbeat=null,retry=null,closed=false;
function setStatus(s){statusEl.textContent=({online:"Online",idle:"Idle",dnd:"Do Not Disturb",offline:"Offline"})[s]||"Offline";dot.className="presence "+(s||"offline")}
function render(data){if(!data)return;const user=data.discord_user||{};nameEl.textContent=user.global_name||user.display_name||user.username||"Discord user";if(user.avatar){const ext=user.avatar.startsWith("a_")?"gif":"webp";avatar.src="https://cdn.discordapp.com/avatars/"+DISCORD_ID+"/"+user.avatar+"."+ext+"?size=256"}else if(user.id){avatar.src="https://cdn.discordapp.com/embed/avatars/"+(Number(user.discriminator||0)%5)+".png"}setStatus(data.discord_status)}
let lanyardFallbackTimer=null;
async function loadDiscordProfile(){try{const controller=new AbortController(),timeout=setTimeout(()=>controller.abort(),7000);const response=await fetch("https://api.lanyard.rest/v1/users/"+DISCORD_ID,{signal:controller.signal,cache:"no-store"});clearTimeout(timeout);if(!response.ok)throw Error("Lanyard HTTP "+response.status);const payload=await response.json();if(payload&&payload.success&&payload.data)render(payload.data)}catch(error){statusEl.textContent="Discord presence unavailable";setStatus("offline")}}
function connect(){if(closed)return;try{socket=new WebSocket("wss://api.lanyard.rest/socket")}catch(error){if(!closed)retry=setTimeout(connect,8000);return}socket.addEventListener("open",()=>{if(lanyardFallbackTimer)clearTimeout(lanyardFallbackTimer)});socket.addEventListener("message",event=>{let p;try{p=JSON.parse(event.data)}catch{return}if(p.op===1&&p.d){if(heartbeat)clearInterval(heartbeat);heartbeat=setInterval(()=>{if(socket&&socket.readyState===WebSocket.OPEN)socket.send(JSON.stringify({op:3}))},p.d.heartbeat_interval);socket.send(JSON.stringify({op:2,d:{subscribe_to_id:DISCORD_ID}}))}if(p.op===0&&p.d)render(p.d)});socket.addEventListener("close",()=>{if(heartbeat)clearInterval(heartbeat);if(!closed)retry=setTimeout(connect,8000)});socket.addEventListener("error",()=>{if(socket&&socket.readyState===WebSocket.OPEN)socket.close()})}
loadDiscordProfile();connect();window.addEventListener("pagehide",()=>{closed=true;if(heartbeat)clearInterval(heartbeat);if(retry)clearTimeout(retry);if(lanyardFallbackTimer)clearTimeout(lanyardFallbackTimer);if(socket)socket.close()});
const canvas=document.getElementById("snow"),ctx=canvas.getContext("2d",{alpha:true});let flakes=[],w=0,h=0,raf=0;
function resize(){const d=Math.min(devicePixelRatio||1,1.5);w=innerWidth;h=innerHeight;canvas.width=Math.round(w*d);canvas.height=Math.round(h*d);ctx.setTransform(d,0,0,d,0,0);flakes=Array.from({length:Math.min(48,Math.max(22,Math.round(w/18)))},()=>({x:Math.random()*w,y:Math.random()*h,r:.7+Math.random()*1.7,v:.35+Math.random()*.75,dr:(Math.random()-.5)*.35,a:.25+Math.random()*.48}))}
function snow(){ctx.clearRect(0,0,w,h);for(const f of flakes){ctx.beginPath();ctx.fillStyle="rgba(235,240,255,"+f.a+")";ctx.arc(f.x,f.y,f.r,0,Math.PI*2);ctx.fill();f.y+=f.v;f.x+=f.dr;if(f.y>h+4){f.y=-4;f.x=Math.random()*w}if(f.x<-4)f.x=w+4;if(f.x>w+4)f.x=-4}raf=requestAnimationFrame(snow)}
if(!matchMedia("(prefers-reduced-motion: reduce)").matches){resize();snow();addEventListener("resize",resize,{passive:true});document.addEventListener("visibilitychange",()=>{if(document.hidden)cancelAnimationFrame(raf);else snow()})}


const MUSIC_TRACKS=[
 {title:"ski slopes",artist:"Lex Armani",id:"H-GBVPldA6U"},
 {title:"Godzilla (feat. Juice WRLD)",artist:"Eminem",id:"3qFvCPmee8U"},
 {title:"Monëy so big",artist:"Yeat",id:"w1GBTgxIvcY"},
 {title:"YOSEMITE",artist:"Travis Scott",id:"ykMHDKB0-1o"}
];
let musicIndex=0,ytPlayer=null,ytPlayerReady=false,ytApiPromise=null,ytPendingPlay=false,musicPlaying=false,repeatMode=0,shuffleEnabled=false;
const musicShell=document.getElementById("music-shell");
const musicIsland=document.getElementById("music-island");
const musicPanel=document.getElementById("music-panel");
const musicPlay=document.getElementById("music-play");
const musicState=document.getElementById("music-state");
const lyricScreen=document.getElementById("lyrics-screen");
function trackNow(){return MUSIC_TRACKS[musicIndex]}
function ytThumb(track){return "https://i.ytimg.com/vi/"+track.id+"/hqdefault.jpg"}
const svgPlay='<svg viewBox="0 0 24 24"><path d="M7 4.8v14.4L19 12z"/></svg>';
const svgPause='<svg viewBox="0 0 24 24"><path d="M7 5h3v14H7zM14 5h3v14h-3z"/></svg>';
function renderMusicTrack(){
 const track=trackNow(),thumb=ytThumb(track);
 document.getElementById("music-island-title").textContent=track.title;
 document.getElementById("music-island-artist").textContent=track.artist;
 document.getElementById("music-island-art").src=thumb;
 document.getElementById("music-panel-title").textContent=track.title;
 document.getElementById("music-panel-artist").textContent=track.artist;
 document.getElementById("youtube-music-link").href="https://music.youtube.com/watch?v="+track.id;
 document.getElementById("lyrics-backdrop").src=thumb;
 document.getElementById("lyrics-cover").src=thumb;
 document.getElementById("lyrics-title").textContent=track.title;
 document.getElementById("lyrics-artist").textContent=track.artist;
 if(lyricScreen&&!lyricScreen.hidden)loadLyrics();
}
function setMusicPlaying(value){
 musicPlaying=!!value;
 musicPlay.innerHTML=musicPlaying?svgPause:svgPlay;
 musicPlay.setAttribute("aria-label",musicPlaying?"Pause":"Play");
 musicPlay.title=musicPlaying?"Pause":"Play";
 musicState.textContent=musicPlaying?"Playing":"Paused";
}
function renderModes(){
 const repeat=document.getElementById("music-repeat"),shuffle=document.getElementById("music-shuffle");
 repeat.classList.toggle("active",repeatMode!==0);
 repeat.setAttribute("aria-label",["Repeat off","Repeat all","Repeat one"][repeatMode]);
 repeat.title=["Repeat off","Repeat all","Repeat one"][repeatMode];
 document.getElementById("repeat-one").hidden=repeatMode!==2;
 shuffle.classList.toggle("active",shuffleEnabled);
 shuffle.setAttribute("aria-pressed",String(shuffleEnabled));
}
function openMusicPanel(){
 const open=musicPanel.hidden;
 musicPanel.hidden=!open;
 musicIsland.setAttribute("aria-expanded",String(open));
 if(open)ensureYoutubePlayer();
}
musicIsland.addEventListener("click",openMusicPanel);
document.addEventListener("pointerdown",function(event){
 if(!musicPanel.hidden&&!musicShell.contains(event.target)){
  if(musicPlaying)pauseCurrent();
  musicPanel.hidden=true;musicIsland.setAttribute("aria-expanded","false");
 }
});
function ensureYoutubePlayer(){
 if(ytPlayer)return;
 function createPlayer(){
  if(ytPlayer)return;
  ytPlayer=new YT.Player("youtube-player",{
   width:"280",height:"200",videoId:trackNow().id,
   playerVars:{autoplay:0,controls:1,playsinline:1,rel:0,enablejsapi:1,origin:window.location.origin},
   events:{
    onReady:function(event){ytPlayerReady=true;if(ytPendingPlay){ytPendingPlay=false;event.target.playVideo()}},
    onStateChange:function(event){
     if(event.data===YT.PlayerState.PLAYING){musicPlaying=true;musicPlay.innerHTML=svgPause;musicPlay.setAttribute("aria-label","Pause");musicState.textContent="Playing"}
     else if(event.data===YT.PlayerState.PAUSED){setMusicPlaying(false)}
     else if(event.data===YT.PlayerState.ENDED){
      setMusicPlaying(false);
      if(repeatMode===2){ytPlayer.seekTo(0,true);ytPlayer.playVideo()}
      else playNextTrack(true);
     }
    },
    onError:function(){setMusicPlaying(false);musicState.textContent="Unavailable · open YouTube Music"}
   }
  });
 }
 if(window.YT&&window.YT.Player){createPlayer();return}
 if(!ytApiPromise){
  ytApiPromise=new Promise(function(resolve,reject){
   const oldCallback=window.onYouTubeIframeAPIReady;
   window.onYouTubeIframeAPIReady=function(){if(typeof oldCallback==="function")oldCallback();resolve()};
   const script=document.createElement("script");script.src="https://www.youtube.com/iframe_api";script.async=true;
   script.onerror=function(){musicState.textContent="YouTube player unavailable";reject(new Error("YouTube API unavailable"))};
   document.head.appendChild(script);
  });
 }
 ytApiPromise.then(createPlayer).catch(function(){musicState.textContent="YouTube player unavailable"});
}
function playCurrent(){
 if(musicPanel.hidden){musicPanel.hidden=false;musicIsland.setAttribute("aria-expanded","true")}
 ytPendingPlay=true;ensureYoutubePlayer();
 if(ytPlayer&&ytPlayerReady){ytPendingPlay=false;ytPlayer.playVideo()}
}
function pauseCurrent(){if(ytPlayer&&ytPlayerReady)ytPlayer.pauseVideo()}
function toggleMusic(){if(musicPlaying)pauseCurrent();else playCurrent()}
musicPlay.addEventListener("click",toggleMusic);
function selectTrack(index,autoplay){
 if(index<0||index>=MUSIC_TRACKS.length)return;
 musicIndex=index;renderMusicTrack();musicState.textContent=autoplay?"Loading track…":"Ready";
 if(ytPlayer&&ytPlayerReady){
  if(autoplay)ytPlayer.loadVideoById(trackNow().id);
  else ytPlayer.cueVideoById(trackNow().id);
 }else if(autoplay){ytPendingPlay=true;ensureYoutubePlayer()}
}
function randomNext(){
 if(MUSIC_TRACKS.length<2)return musicIndex;
 let next=musicIndex;
 while(next===musicIndex)next=Math.floor(Math.random()*MUSIC_TRACKS.length);
 return next;
}
function playNextTrack(){
 if(shuffleEnabled){selectTrack(randomNext(),true);return}
 if(musicIndex<MUSIC_TRACKS.length-1){selectTrack(musicIndex+1,true);return}
 if(repeatMode===1){selectTrack(0,true);return}
 if(ytPlayer&&ytPlayerReady)ytPlayer.stopVideo();
 setMusicPlaying(false);musicState.textContent="Queue finished";
}
document.getElementById("music-next").addEventListener("click",playNextTrack);
document.getElementById("music-previous").addEventListener("click",function(){
 if(ytPlayer&&ytPlayerReady&&ytPlayer.getCurrentTime()>3){ytPlayer.seekTo(0,true);return}
 if(shuffleEnabled){selectTrack(randomNext(),true);return}
 if(musicIndex>0)selectTrack(musicIndex-1,true);
 else if(repeatMode===1)selectTrack(MUSIC_TRACKS.length-1,true);
 else if(ytPlayer&&ytPlayerReady)ytPlayer.seekTo(0,true);
});
document.getElementById("music-repeat").addEventListener("click",function(){repeatMode=(repeatMode+1)%3;renderModes()});
document.getElementById("music-shuffle").addEventListener("click",function(){shuffleEnabled=!shuffleEnabled;renderModes()});
let lyricEntries=[],lyricTrackKey="",lyricFetchToken=0,lyricSyncTimer=null,activeLyricIndex=-1;
const lyricsStage=document.getElementById("lyrics-stage");
const lyricsLines=document.getElementById("lyrics-lines");
const lyricsLoading=document.getElementById("lyrics-loading");
const lyricsEmpty=document.getElementById("lyrics-empty");
const lyricsStatus=document.getElementById("lyrics-status");
const lyricCache=new Map();
function setLyricsState(state,message){
 lyricsStage.classList.toggle("loading",state==="loading");
 lyricsStage.classList.toggle("empty",state==="empty");
 lyricsLoading.hidden=state!=="loading";
 lyricsEmpty.hidden=state!=="empty";
 lyricsLoading.textContent=message||"Finding synchronized lyrics…";
}
function parseLrc(value){
 const rows=[];
 for(const raw of value.split(/\r?\n/)){
  const matches=[...raw.matchAll(/\[(\d{1,2}):(\d{2})(?:\.(\d{1,3}))?\]/g)];
  const text=raw.replace(/\[[^\]]+\]/g,"").trim();
  if(!text||!matches.length)continue;
  for(const m of matches){
   const fraction=(m[3]||"").padEnd(3,"0");
   rows.push({time:Number(m[1])*60+Number(m[2])+Number(fraction||0)/1000,text});
  }
 }
 return rows.sort((a,b)=>a.time-b.time);
}
async function fetchTrackLyrics(track){
 const key=(track.artist+"|"+track.title).toLowerCase();
 if(lyricCache.has(key))return lyricCache.get(key);
 const url="/api/lyrics?track_name="+encodeURIComponent(track.title)+"&artist_name="+encodeURIComponent(track.artist);
 const response=await fetch(url,{headers:{Accept:"application/json"},cache:"no-store"});
 const payload=await response.json().catch(()=>({}));
 if(!response.ok)throw new Error(payload.error||"Lyrics request failed ("+response.status+")");
 const parsed=parseLrc(payload.syncedLyrics||"");
 lyricCache.set(key,parsed);
 return parsed;
}
function drawLyrics(entries){
 lyricsLines.replaceChildren();
 entries.forEach((entry,index)=>{
  const line=document.createElement("div");
  line.className="lyric-line";
  line.textContent=entry.text;
  line.dataset.index=String(index);
  lyricsLines.appendChild(line);
 });
}
async function loadLyrics(){
 const track=trackNow(),key=track.artist+"|"+track.title,token=++lyricFetchToken;
 lyricTrackKey=key;activeLyricIndex=-1;lyricEntries=[];setLyricsState("loading");
 lyricsLines.replaceChildren();
 try{
  const entries=await fetchTrackLyrics(track);
  if(token!==lyricFetchToken||key!==lyricTrackKey)return;
  if(!entries.length){setLyricsState("empty");lyricsStatus.textContent="No timed match found · LRCLIB";return}
  lyricEntries=entries;drawLyrics(entries);setLyricsState("ready");
  lyricsStatus.textContent="Synchronized lyrics · LRCLIB";
  syncLyrics();
 }catch(error){
  if(token!==lyricFetchToken)return;
  setLyricsState("empty");lyricsStatus.textContent="Lyrics service unavailable";
 }
}
function syncLyrics(){
 if(!lyricEntries.length||!ytPlayer||!ytPlayerReady||typeof ytPlayer.getCurrentTime!=="function")return;
 let time=0;try{time=ytPlayer.getCurrentTime()}catch{return}
 let next=-1;
 for(let i=0;i<lyricEntries.length;i++){if(lyricEntries[i].time<=time+.12)next=i;else break}
 if(next===activeLyricIndex)return;
 activeLyricIndex=next;
 const lines=lyricsLines.children;
 for(let i=0;i<lines.length;i++)lines[i].classList.toggle("active",i===next);
 if(next>=0&&lines[next])lines[next].scrollIntoView({behavior:"smooth",block:"center"});
}
function startLyricSync(){
 if(lyricSyncTimer)clearInterval(lyricSyncTimer);
 lyricSyncTimer=setInterval(syncLyrics,180);
}
document.getElementById("lyrics-open").addEventListener("click",function(event){
 event.preventDefault();lyricScreen.hidden=false;musicPanel.hidden=true;musicIsland.setAttribute("aria-expanded","false");
 loadLyrics();startLyricSync();
});
document.getElementById("lyrics-retry").addEventListener("click",loadLyrics);
document.getElementById("lyrics-close").addEventListener("click",function(){lyricScreen.hidden=true;if(lyricSyncTimer)clearInterval(lyricSyncTimer)});
document.addEventListener("keydown",function(event){
 if(event.key==="Escape"){lyricScreen.hidden=true;musicPanel.hidden=true;musicIsland.setAttribute("aria-expanded","false");if(lyricSyncTimer)clearInterval(lyricSyncTimer)}
});

// Native WebGL laptop model with rounded aluminium edges and a detailed Windows desktop.
(function(){
 const canvas=document.getElementById("pavilion-webgl");
 if(!canvas)return;
 const fallback=document.getElementById("workstation-fallback");
 let gl;
 try{gl=canvas.getContext("webgl",{alpha:true,antialias:true,powerPreference:"high-performance"})}catch(error){gl=null}
 if(!gl){fallback.style.display="grid";return}
 const vertexSource="attribute vec3 aPosition;attribute vec3 aNormal;attribute vec3 aColor;uniform mat4 uViewProjection;varying vec3 vNormal;varying vec3 vColor;varying vec3 vWorld;void main(){vNormal=aNormal;vColor=aColor;vWorld=aPosition;gl_Position=uViewProjection*vec4(aPosition,1.0);}";
 const fragmentSource="precision mediump float;varying vec3 vNormal;varying vec3 vColor;varying vec3 vWorld;void main(){vec3 n=normalize(vNormal);vec3 viewDir=normalize(vec3(0.0,0.32,1.0));vec3 key=normalize(vec3(-0.48,0.82,0.56));vec3 fill=normalize(vec3(0.72,0.24,0.42));vec3 rimLight=normalize(vec3(0.12,0.36,-0.92));float ndl=max(dot(n,key),0.0);float fillLight=max(dot(n,fill),0.0);float rim=pow(1.0-max(dot(n,viewDir),0.0),2.4);vec3 halfA=normalize(key+viewDir);vec3 halfB=normalize(rimLight+viewDir);float rough=.28;float spec=pow(max(dot(n,halfA),0.0),mix(72.0,18.0,rough));float studio=pow(max(dot(n,halfB),0.0),24.0);float brush=sin(vWorld.z*420.0+vWorld.x*18.0)*.012;float ambientOcclusion=mix(.78,1.0,smoothstep(-.18,.9,vWorld.y));vec3 base=vColor+vec3(brush);vec3 color=base*(.27+.62*ndl+.22*fillLight)*ambientOcclusion+vec3(.72,.79,.94)*spec*.42+vec3(.52,.65,.88)*studio*.19+vec3(.22,.3,.48)*rim*.2;float glass=step(.045,vColor.b-vColor.r)*step(.04,vColor.b-vColor.g);float reflection=pow(max(dot(reflect(-key,n),viewDir),0.0),7.0);color=mix(color,color+vec3(.38,.48,.68)*reflection*.24,glass);gl_FragColor=vec4(color,1.0);}";
 function compile(type,source){const shader=gl.createShader(type);gl.shaderSource(shader,source);gl.compileShader(shader);if(!gl.getShaderParameter(shader,gl.COMPILE_STATUS))throw new Error(gl.getShaderInfoLog(shader));return shader}
 let program;
 try{program=gl.createProgram();gl.attachShader(program,compile(gl.VERTEX_SHADER,vertexSource));gl.attachShader(program,compile(gl.FRAGMENT_SHADER,fragmentSource));gl.linkProgram(program);if(!gl.getProgramParameter(program,gl.LINK_STATUS))throw new Error(gl.getProgramInfoLog(program))}catch(error){fallback.style.display="grid";return}
 gl.useProgram(program);
 const data=[];
 const clamp=(v,a,b)=>Math.max(a,Math.min(b,v));
 const normalize=v=>{const length=Math.hypot(v[0],v[1],v[2])||1;return[v[0]/length,v[1]/length,v[2]/length]};
 function rotateX(v,angle){const c=Math.cos(angle),s=Math.sin(angle);return[v[0],v[1]*c-v[2]*s,v[1]*s+v[2]*c]}
 function roundedBox(cx,cy,cz,width,height,depth,radius,color,rx=0,segments=4){
  const half=[width/2,height/2,depth/2],round=clamp(radius,.001,Math.min(...half)*.45);
  const faces=[
   {axis:0,sign:1,u:1,v:2},{axis:0,sign:-1,u:1,v:2},
   {axis:1,sign:1,u:0,v:2},{axis:1,sign:-1,u:0,v:2},
   {axis:2,sign:1,u:0,v:1},{axis:2,sign:-1,u:0,v:1}
  ];
  function vertex(face,u,v){
   const raw=[0,0,0];raw[face.axis]=face.sign*half[face.axis];raw[face.u]=(u*2-1)*half[face.u];raw[face.v]=(v*2-1)*half[face.v];
   const core=raw.map((value,index)=>clamp(value,-half[index]+round,half[index]-round));
   const normal=normalize(raw.map((value,index)=>value-core[index]));
   const point=core.map((value,index)=>value+normal[index]*round);
   const p=rotateX(point,rx),n=rotateX(normal,rx);
   return[[p[0]+cx,p[1]+cy,p[2]+cz],n];
  }
  function push(v){data.push(v[0][0],v[0][1],v[0][2],v[1][0],v[1][1],v[1][2],color[0],color[1],color[2])}
  for(const face of faces){
   for(let y=0;y<segments;y++)for(let x=0;x<segments;x++){
    const u0=x/segments,u1=(x+1)/segments,v0=y/segments,v1=(y+1)/segments;
    const p00=vertex(face,u0,v0),p10=vertex(face,u1,v0),p11=vertex(face,u1,v1),p01=vertex(face,u0,v1);
    [p00,p10,p11,p00,p11,p01].forEach(push);
   }
  }
 }
 const silver=[.63,.68,.75],silverLight=[.76,.8,.87],edge=[.38,.43,.51],black=[.035,.045,.065],key=[.105,.12,.15],keyTop=[.16,.18,.22],screen=[.018,.035,.065],blue=[.075,.32,.96];
 function box(x,y,z,w,h,d,c,r=.06,rx=0,segments=4){roundedBox(x,y,z,w,h,d,r,c,rx,segments)}
 // Thin lower shell, upper deck and polished rim.
 box(0,0,0,5.22,.24,3.42,silver,.16);
 box(0,.125,.025,5.08,.025,3.29,silverLight,.09);
 box(0,-.128,0,5.05,.045,3.25,edge,.06);
 // Keyboard inset and individual rounded keycaps.
 box(0,.156,-.68,4.42,.035,1.34,[.23,.26,.31],.12);
 for(let row=0;row<5;row++){
  for(let col=0;col<14;col++){
   if(row===4&&col>=4&&col<=9)continue;
   const x=-1.98+col*.305,z=-1.18+row*.235;
   const wide=(col===0||col===13)? .25:.245;
   box(x,.205,z,wide,.075,.17,key,.035,0,3);
   box(x,.244,z,wide-.035,.012,.132,keyTop,.018,0,2);
  }
 }
 // Wide modifier keys and spacebar.
 box(0,.205,-.24,1.62,.075,.17,key,.035,0,3);
 box(0,.244,-.24,1.55,.012,.13,keyTop,.018,0,2);
 // Trackpad, precision bevel and shallow inner surface.
 box(0,.16,.96,1.36,.035,.78,edge,.12);
 box(0,.183,.96,1.31,.018,.73,silverLight,.105);
 box(0,.197,.96,1.1,.008,.59,[.69,.73,.8],.08);
 // Glass trackpad topcoat and fine perimeter glint.
 box(0,.204,.96,1.04,.004,.55,[.79,.82,.88],.07);
 box(0,.207,.665,1.0,.003,.008,[.91,.94,.99],.004,0,2);

 // Speaker perforations on both sides of the keyboard well.
 for(let side of [-1,1])for(let i=0;i<16;i++){
  const z=-1.18+i*.061;
  box(side*2.34,.158,z,.032,.012,.023,[.3,.34,.4],.01,0,2);
 }
 // Keyboard perimeter light-guide and restrained per-key backlight.
 box(0,.177,-.68,4.48,.012,1.38,[.10,.17,.30],.13);
 for(let row=0;row<5;row++)for(let col=0;col<14;col++){
  if(row===4&&col>=4&&col<=9)continue;
  const x=-1.98+col*.305,z=-1.18+row*.235;
  box(x,.252,z,.12,.006,.012,[.18,.34,.62],.006,0,2);
 }
 // Precision-cut side I/O: recessed dark apertures with metallic inner lips.
 for(let side of [-1,1]){
  box(side*2.615,-.005,-.92,.018,.105,.34,[.12,.15,.2],.018);
  box(side*2.615,-.005,-.36,.018,.075,.2,[.10,.13,.18],.018);
  box(side*2.615,-.005,.12,.018,.085,.26,[.12,.15,.2],.018);
  box(side*2.615,-.005,.72,.018,.065,.14,[.10,.13,.18],.015);
  // Fine speaker grille perforations near the hinge.
  for(let i=0;i<18;i++)box(side*2.39,.158,-1.26+i*.055,.022,.01,.012,[.22,.27,.35],.005,0,2);
 }
 // Bottom intake slots, rubber isolation feet and recessed service seams.
 for(let row=0;row<3;row++)for(let col=0;col<17;col++)
  box(-1.75+col*.218,-.153,.15+row*.095,.13,.012,.026,[.22,.26,.32],.012,0,2);
 for(let x of [-2.12,2.12])for(let z of [-1.35,1.34])
  box(x,-.17,z,.48,.055,.34,[.075,.085,.105],.12);
 box(0,-.17,-.02,2.4,.012,.035,[.31,.35,.42],.015);
 // Front lip, hinge mounts and two metal hinge barrels.
 box(0,-.015,1.69,4.45,.075,.12,[.48,.53,.6],.035);
 for(const x of [-1.55,1.55]){
  box(x,.19,-1.59,.92,.17,.2,[.43,.48,.56],.07);
  box(x,.23,-1.61,.72,.13,.15,[.65,.69,.76],.06);
 }
 // Articulated clutch hinge: layered knuckles, end caps and dark pivot line.
 for(const x of [-1.62,1.62]){
  box(x,.34,-1.57,.76,.22,.25,[.55,.60,.69],.105);
  box(x,.35,-1.70,.58,.12,.09,[.28,.33,.42],.04);
  box(x,.35,-1.75,.42,.055,.045,[.74,.78,.85],.02);
 }
 // Display lid: thin aluminium back, dark bezel and glass screen surface.
 const lidAngle=-.12,lidY=1.79,lidZ=-1.58;
 box(0,lidY,lidZ,5.18,3.42,.16,[.61,.66,.74],.16,lidAngle);
 box(0,lidY,lidZ+.095,5.02,3.26,.045,[.045,.052,.067],.085,lidAngle);
 box(0,lidY,lidZ+.124,4.83,3.06,.018,screen,.05,lidAngle);
 // Glossy glass cover catches the studio strip lights.
 box(0,lidY+.72,lidZ+.137,3.95,.035,.008,[.12,.17,.25],.014,lidAngle,3);
 box(-1.45,lidY+.88,lidZ+.138,.62,.018,.008,[.19,.24,.34],.008,lidAngle,3);

 // Windows 11-style display details, drawn as actual geometry.
 box(0,lidY-.97,lidZ+.143,4.62,.12,.012,[.045,.063,.095],.035,lidAngle,3);
 box(-1.63,lidY-.97,lidZ+.154,.62,.075,.014,[.09,.12,.18],.025,lidAngle,3);
 for(let row=0;row<2;row++)for(let col=0;col<2;col++)
  box(.02+col*.13,lidY+.12+row*.13,lidZ+.153,.105,.105,.018,blue,.018,lidAngle,3);
 for(let i=0;i<5;i++){
  const y=lidY+.94-i*.28;
  box(2.12,y,lidZ+.153,.12,.12,.018,[.11+i*.025,.28+i*.02,.62+i*.025],.02,lidAngle,3);
  box(1.88,y,lidZ+.153,.13,.025,.018,[.35,.4,.5],.012,lidAngle,2);
 }
 box(0,lidY-1.48,lidZ+.153,.11,.035,.016,[.45,.49,.56],.015,lidAngle,3);
 // Camera and tiny status LED at the upper bezel.
 box(0,lidY+1.56,lidZ+.15,.075,.045,.014,[.018,.022,.03],.02,lidAngle,3);
 box(.13,lidY+1.56,lidZ+.15,.025,.025,.014,[.22,.3,.42],.012,lidAngle,3);
 // Create one compact vertex buffer, keeping draw calls low for mobile GPUs.
 const buffer=gl.createBuffer();gl.bindBuffer(gl.ARRAY_BUFFER,buffer);gl.bufferData(gl.ARRAY_BUFFER,new Float32Array(data),gl.STATIC_DRAW);
 const stride=36,position=gl.getAttribLocation(program,"aPosition"),normal=gl.getAttribLocation(program,"aNormal"),color=gl.getAttribLocation(program,"aColor");
 gl.enableVertexAttribArray(position);gl.vertexAttribPointer(position,3,gl.FLOAT,false,stride,0);
 gl.enableVertexAttribArray(normal);gl.vertexAttribPointer(normal,3,gl.FLOAT,false,stride,12);
 gl.enableVertexAttribArray(color);gl.vertexAttribPointer(color,3,gl.FLOAT,false,stride,24);
 const uVP=gl.getUniformLocation(program,"uViewProjection");
 function multiply(a,b){const out=new Array(16);for(let c=0;c<4;c++)for(let r=0;r<4;r++)out[c*4+r]=a[r]*b[c*4]+a[4+r]*b[c*4+1]+a[8+r]*b[c*4+2]+a[12+r]*b[c*4+3];return out}
 function perspective(fov,aspect,near,far){const t=1/Math.tan(fov/2),nf=1/(near-far);return[t/aspect,0,0,0,0,t,0,0,0,0,(far+near)*nf,-1,0,0,2*far*near*nf,0]}
 const dot=(a,b)=>a[0]*b[0]+a[1]*b[1]+a[2]*b[2],cross=(a,b)=>[a[1]*b[2]-a[2]*b[1],a[2]*b[0]-a[0]*b[2],a[0]*b[1]-a[1]*b[0]];
 function lookAt(eye,target,up){const z=normalize([eye[0]-target[0],eye[1]-target[1],eye[2]-target[2]]),x=normalize(cross(up,z)),y=cross(z,x);return[x[0],y[0],z[0],0,x[1],y[1],z[1],0,x[2],y[2],z[2],0,-dot(x,eye),-dot(y,eye),-dot(z,eye),1]}
 const camera={yaw:-.58,pitch:.25,drag:false,lastX:0,lastY:0};
 let raf=0,paused=false,lastFrame=0;
 function resize(){const rect=canvas.getBoundingClientRect(),dpr=Math.min(window.devicePixelRatio||1,1.45),width=Math.max(1,Math.round(rect.width*dpr)),height=Math.max(1,Math.round(rect.height*dpr));if(canvas.width!==width||canvas.height!==height){canvas.width=width;canvas.height=height;gl.viewport(0,0,width,height)}}
 function draw(time){resize();const width=canvas.width,height=canvas.height,aspect=width/height;gl.enable(gl.DEPTH_TEST);gl.disable(gl.CULL_FACE);gl.clearColor(0,0,0,0);gl.clear(gl.COLOR_BUFFER_BIT|gl.DEPTH_BUFFER_BIT);
  const radius=aspect<.82?8.2:6.8,target=[0,1.48,0],eye=[Math.sin(camera.yaw)*radius,target[1]+Math.sin(camera.pitch)*radius,Math.cos(camera.yaw)*radius];
  const vp=multiply(perspective(42*Math.PI/180,aspect,.1,50),lookAt(eye,target,[0,1,0]));
  gl.uniformMatrix4fv(uVP,false,new Float32Array(vp));gl.drawArrays(gl.TRIANGLES,0,data.length/9);
 }
 function loop(time){if(paused)return;if(!camera.drag)camera.yaw+=.000018*(time-(lastFrame||time));lastFrame=time;draw(time);raf=requestAnimationFrame(loop)}
 function start(){if(raf)cancelAnimationFrame(raf);paused=false;lastFrame=0;raf=requestAnimationFrame(loop)}
 function stop(){paused=true;cancelAnimationFrame(raf);raf=0}
 canvas.addEventListener("pointerdown",event=>{camera.drag=true;camera.lastX=event.clientX;camera.lastY=event.clientY;try{canvas.setPointerCapture(event.pointerId)}catch(error){}});
 canvas.addEventListener("pointermove",event=>{if(!camera.drag)return;camera.yaw-=(event.clientX-camera.lastX)*.008;camera.pitch=clamp(camera.pitch+(event.clientY-camera.lastY)*.006,-.12,.72);camera.lastX=event.clientX;camera.lastY=event.clientY});
 canvas.addEventListener("pointerup",()=>camera.drag=false);canvas.addEventListener("pointercancel",()=>camera.drag=false);
 const specs=document.getElementById("workstation-specs"),modalVisual=document.getElementById("workstation-modal-visual"),frame=document.getElementById("workstation-frame");
 const openSpecs=()=>{document.body.appendChild(specs);modalVisual.appendChild(canvas);specs.hidden=false;document.body.style.overflow="hidden";resize();start()};
 const closeSpecs=()=>{frame.insertBefore(canvas,document.getElementById("workstation-fallback"));specs.hidden=true;frame.appendChild(specs);document.body.style.overflow="";resize();start()};
 document.getElementById("workstation-explore").addEventListener("click",openSpecs);
 document.getElementById("workstation-specs-close").addEventListener("click",closeSpecs);
 specs.addEventListener("click",event=>{if(event.target===specs)closeSpecs()});
 document.addEventListener("keydown",event=>{if(event.key==="Escape"&&!specs.hidden)closeSpecs()});
 document.addEventListener("visibilitychange",()=>{if(document.hidden)stop();else start()});
 if("ResizeObserver"in window)new ResizeObserver(resize).observe(canvas);
 start();
})();

renderModes();renderMusicTrack();

</script>
</body></html>"###;
