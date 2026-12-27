pub const PAGE: &str = r###"<!doctype html>
<html lang="en">
<head>
<meta charset="utf-8"><meta name="viewport" content="width=device-width,initial-scale=1">
<meta name="theme-color" content="#090909">
<meta name="description" content="Aether — software, tools and systems.">
<title>Aether</title>
<link rel="icon" type="image/webp" href="/assets/aether-icon.webp">
<link rel="preconnect" href="https://fonts.googleapis.com"><link rel="preconnect" href="https://fonts.gstatic.com" crossorigin>
<link href="https://fonts.googleapis.com/css2?family=Chewy&display=swap" rel="stylesheet">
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
@media(max-width:560px){
 .page{width:calc(100% - 42px);padding:30px 0 48px}
 .header-art{width:86px;height:44px}
 .profile{align-items:flex-start;flex-direction:column;margin:29px 0 27px;gap:19px}
 .socials{gap:19px;padding-left:2px}
 .intro{font-size:22px;line-height:1.7;margin-bottom:55px}
 .section{margin-top:56px}.section-head{margin-bottom:22px}
 .project{gap:11px;margin-bottom:22px}.project-image{width:36px;height:36px;flex-basis:36px}
 .project-copy{font-size:18px;line-height:1.7}.work-date{font-size:12px}
}
@media(prefers-reduced-motion:reduce){html{scroll-behavior:auto}.social{transition:none}}

/* Liquid Glass music island */
header{display:grid;grid-template-columns:minmax(0,1fr) auto minmax(0,1fr);align-items:center;column-gap:14px;position:relative}
.brand{justify-self:start}
.header-art{justify-self:end}
.music-shell{position:relative;z-index:25;justify-self:center;font-family:Arial,Helvetica,sans-serif;min-width:0}
.music-island{width:clamp(205px,33vw,268px);height:54px;padding:6px 9px 6px 7px;display:flex;align-items:center;gap:10px;border:1px solid rgba(255,255,255,.17);border-radius:999px;background:linear-gradient(145deg,rgba(255,255,255,.16),rgba(255,255,255,.055) 42%,rgba(0,0,0,.32));box-shadow:0 12px 35px rgba(0,0,0,.38),inset 0 1px 0 rgba(255,255,255,.2),inset 0 -1px 0 rgba(255,255,255,.035);backdrop-filter:blur(28px) saturate(1.8);-webkit-backdrop-filter:blur(28px) saturate(1.8);color:#f4f4f5;cursor:pointer;text-align:left;transition:background .2s,border-color .2s,transform .2s;overflow:hidden}
.music-island:hover{background:linear-gradient(145deg,rgba(255,255,255,.2),rgba(255,255,255,.075) 42%,rgba(0,0,0,.32));border-color:rgba(255,255,255,.28);transform:translateY(-1px)}
.music-island:focus-visible,.music-btn:focus-visible,.queue-item:focus-visible,.lyrics-action:focus-visible{outline:2px solid #fff;outline-offset:3px}
.music-island-art{width:39px;height:39px;flex:0 0 39px;object-fit:cover;border-radius:50%;background:#242126;box-shadow:0 0 0 1px rgba(255,255,255,.16)}
.music-island-copy{display:flex;flex:1;min-width:0;flex-direction:column;gap:2px;font-family:Arial,Helvetica,sans-serif}
.music-island-title{font-size:12px;font-weight:650;letter-spacing:.01em;white-space:nowrap;overflow:hidden;text-overflow:ellipsis}
.music-island-artist{font-size:10px;color:rgba(255,255,255,.58);white-space:nowrap;overflow:hidden;text-overflow:ellipsis}
.music-wave{display:flex;align-items:center;gap:2px;height:18px;flex:0 0 16px;opacity:.8}
.music-wave i{display:block;width:2px;border-radius:2px;background:#eee;height:5px}
.music-wave i:nth-child(2){height:11px}.music-wave i:nth-child(3){height:15px}.music-wave i:nth-child(4){height:8px}
.music-shell.is-playing .music-wave i{animation:wave .72s ease-in-out infinite alternate}
.music-shell.is-playing .music-wave i:nth-child(2){animation-delay:.16s}.music-shell.is-playing .music-wave i:nth-child(3){animation-delay:.31s}.music-shell.is-playing .music-wave i:nth-child(4){animation-delay:.08s}
@keyframes wave{to{transform:scaleY(.35);opacity:.5}}
.music-panel{position:absolute;left:50%;top:calc(100% + 13px);transform:translateX(-50%);width:min(390px,calc(100vw - 38px));padding:15px;border:1px solid rgba(255,255,255,.17);border-radius:23px;background:linear-gradient(145deg,rgba(43,43,48,.88),rgba(15,15,18,.9));box-shadow:0 24px 70px rgba(0,0,0,.62),inset 0 1px 0 rgba(255,255,255,.12);backdrop-filter:blur(34px) saturate(1.7);-webkit-backdrop-filter:blur(34px) saturate(1.7);color:#f5f5f6;font-family:Arial,Helvetica,sans-serif}
.music-panel[hidden]{display:none!important}
.music-panel-head{display:flex;justify-content:space-between;align-items:center;margin:0 2px 12px;font:600 12px Arial,sans-serif;color:rgba(255,255,255,.68);letter-spacing:.08em;text-transform:uppercase}
.music-panel-head button,.lyrics-action{border:0;background:transparent;color:#eee;font:600 12px Arial,sans-serif;cursor:pointer}
.youtube-frame{width:100%;aspect-ratio:16/9;min-height:200px;overflow:hidden;border-radius:15px;background:#050505;box-shadow:0 8px 25px rgba(0,0,0,.35)}
.youtube-frame iframe{width:100%;height:100%;min-height:200px;border:0;display:block}
.music-controls{display:flex;align-items:center;justify-content:center;gap:13px;padding:13px 0 10px}
.music-btn{width:38px;height:38px;display:grid;place-items:center;border-radius:50%;border:1px solid rgba(255,255,255,.14);background:rgba(255,255,255,.075);color:white;font:600 17px Arial,sans-serif;cursor:pointer}
.music-btn.primary{width:44px;height:44px;background:#f2f2f2;color:#111;border-color:#fff;font-size:19px}
.music-btn:hover{background:rgba(255,255,255,.17)}.music-btn.primary:hover{background:#fff}
.music-actions{display:flex;justify-content:space-between;align-items:center;gap:12px}
.music-track-state{font:11px Arial,sans-serif;color:rgba(255,255,255,.48)}
.music-open-link{font:600 11px Arial,sans-serif;color:rgba(255,255,255,.78);text-decoration:none}
.music-open-link:hover{color:#fff}
.queue-head{font:600 10px Arial,sans-serif;letter-spacing:.1em;text-transform:uppercase;color:rgba(255,255,255,.45);margin:15px 2px 7px}
.music-queue{display:grid;gap:3px}
.queue-item{width:100%;display:flex;align-items:center;gap:10px;text-align:left;padding:7px;border:1px solid transparent;border-radius:12px;background:transparent;color:#eee;cursor:pointer}
.queue-item:hover{background:rgba(255,255,255,.07)}
.queue-item.active{background:rgba(255,255,255,.09);border-color:rgba(255,255,255,.12)}
.queue-cover{width:32px;height:32px;border-radius:8px;object-fit:cover;background:#262329}
.queue-copy{display:flex;min-width:0;flex:1;flex-direction:column;gap:3px;font:600 11px Arial,sans-serif}
.queue-artist{font:10px Arial,sans-serif;color:rgba(255,255,255,.48)}
.queue-index{font:10px Arial,sans-serif;color:rgba(255,255,255,.38)}
.lyrics-screen{position:fixed;inset:0;z-index:1000;overflow:hidden;display:flex;flex-direction:column;padding:clamp(20px,5vw,52px);background:#160d13;color:#f7f4f7;font-family:Arial,Helvetica,sans-serif}
.lyrics-screen[hidden]{display:none!important}
.lyrics-backdrop{position:absolute;inset:-35px;width:calc(100% + 70px);height:calc(100% + 70px);object-fit:cover;filter:blur(36px) brightness(.36) saturate(1.5);transform:scale(1.08);opacity:.75}
.lyrics-shade{position:absolute;inset:0;background:linear-gradient(180deg,rgba(8,8,12,.52),rgba(32,9,20,.3) 45%,rgba(8,8,12,.7))}
.lyrics-top,.lyrics-stage,.lyrics-bottom{position:relative;z-index:1}
.lyrics-top{display:flex;align-items:center;justify-content:space-between;gap:15px}
.lyrics-track{display:flex;align-items:center;gap:13px;min-width:0}
.lyrics-cover{width:55px;height:55px;flex:0 0 55px;border-radius:13px;object-fit:cover;box-shadow:0 8px 28px rgba(0,0,0,.3)}
.lyrics-track-copy{min-width:0;font-family:Arial,Helvetica,sans-serif}
.lyrics-track-title{font-size:15px;font-weight:700;white-space:nowrap;overflow:hidden;text-overflow:ellipsis}
.lyrics-track-artist{font-size:13px;color:rgba(255,255,255,.65);margin-top:4px}
.lyrics-close{width:38px;height:38px;flex:0 0 38px;display:grid;place-items:center;border:1px solid rgba(255,255,255,.16);border-radius:50%;background:rgba(255,255,255,.09);color:#fff;font:18px Arial,sans-serif;cursor:pointer;backdrop-filter:blur(15px)}
.lyrics-stage{flex:1;display:flex;align-items:center;justify-content:center;min-height:0;padding:30px 0}
.lyrics-lines{width:min(100%,650px);text-align:left;font-family:Arial,Helvetica,sans-serif}
.lyric-line{min-height:1.25em;margin:17px 0;color:rgba(255,255,255,.56);font:750 clamp(25px,6.1vw,43px)/1.25 Arial,Helvetica,sans-serif;letter-spacing:-.04em;filter:blur(2.4px);opacity:.32;transform:scale(.98);transform-origin:left center;transition:opacity .35s,filter .35s,transform .35s}
.lyric-line.is-active{color:#fff;filter:blur(0);opacity:1;transform:scale(1);text-shadow:0 4px 25px rgba(0,0,0,.15)}
.lyric-line.is-before{filter:blur(3px);opacity:.22}.lyric-line.is-after{filter:blur(2.7px);opacity:.26}
.lyrics-empty{width:min(420px,100%);text-align:center;margin:auto;color:rgba(255,255,255,.75);font:13px/1.7 Arial,Helvetica,sans-serif}
.lyrics-empty strong{display:block;color:#fff;font-size:18px;margin-bottom:7px}
.lyrics-bottom{display:flex;align-items:center;justify-content:space-between;gap:12px}
.lyrics-controls{display:flex;align-items:center;gap:9px}
.lyrics-action{padding:11px 14px;border:1px solid rgba(255,255,255,.17);border-radius:999px;background:rgba(255,255,255,.1);backdrop-filter:blur(16px);font-size:11px}
.lyrics-action:hover{background:rgba(255,255,255,.17)}
.lyrics-action input{display:none}
.lyrics-note{font:10px Arial,sans-serif;color:rgba(255,255,255,.45)}
@media(max-width:560px){
 header{grid-template-columns:minmax(0,1fr) auto;row-gap:13px;column-gap:8px;padding-bottom:15px}
 .music-shell{grid-column:1/-1;grid-row:2;justify-self:center;width:min(100%,270px)}
 .music-island{width:100%;height:52px}
 .music-panel{top:calc(100% + 10px)}
 .lyrics-screen{padding:20px 20px 25px}
 .lyrics-cover{width:49px;height:49px;flex-basis:49px}
 .lyric-line{font-size:clamp(26px,7.2vw,36px);margin:20px 0}
 .lyrics-bottom{align-items:flex-end}
 .lyrics-note{max-width:115px;text-align:right;line-height:1.5}
}
@media(prefers-reduced-motion:reduce){.music-wave i{animation:none!important}.music-island{transition:none}.lyric-line{transition:none}}

</style>
</head>
<body>
<canvas id="snow" aria-hidden="true"></canvas>
<main class="page">
<header>
<a class="brand" href="/" aria-label="Aether home"><img src="/assets/aether-icon.webp" alt="Aether icon" width="36" height="36"><span>Aether</span></a>
<div class="music-shell" id="music-shell">
<button class="music-island" id="music-island" type="button" aria-label="Open music player" aria-expanded="false" aria-controls="music-panel">
<img class="music-island-art" id="music-island-art" src="https://i.ytimg.com/vi/H-GBVPldA6U/hqdefault.jpg" alt="" width="39" height="39">
<span class="music-island-copy"><span class="music-island-title" id="music-island-title">ski slopes</span><span class="music-island-artist" id="music-island-artist">Lex Amarni</span></span>
<span class="music-wave" aria-hidden="true"><i></i><i></i><i></i><i></i></span>
</button>
<div class="music-panel" id="music-panel" hidden>
<div class="music-panel-head"><span>Now playing</span><button type="button" id="lyrics-open">Lyrics ↗</button></div>
<div class="youtube-frame"><div id="youtube-player"></div></div>
<div class="music-controls">
<button class="music-btn" id="music-previous" type="button" aria-label="Previous track">↶</button>
<button class="music-btn primary" id="music-play" type="button" aria-label="Play">▶</button>
<button class="music-btn" id="music-next" type="button" aria-label="Next track">↠</button>
</div>
<div class="music-actions"><span class="music-track-state" id="music-state">Ready · tap play</span><a class="music-open-link" id="youtube-music-link" href="https://music.youtube.com/watch?v=H-GBVPldA6U" target="_blank" rel="noopener noreferrer">Open in YouTube Music ↗</a></div>
<div class="queue-head">Up next</div>
<div class="music-queue" id="music-queue"></div>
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
<div class="lyrics-track-copy"><div class="lyrics-track-title" id="lyrics-title">ski slopes</div><div class="lyrics-track-artist" id="lyrics-artist">Lex Amarni</div></div>
</div>
<button class="lyrics-close" id="lyrics-close" type="button" aria-label="Close lyrics">×</button>
</div>
<div class="lyrics-stage">
<div class="lyrics-lines" id="lyrics-lines" hidden></div>
<div class="lyrics-empty" id="lyrics-empty"><strong>No synced lyrics loaded</strong>Import an LRC file for this track. Each song keeps its own lyrics and follows playback timing.</div>
</div>
<div class="lyrics-bottom">
<div class="lyrics-controls">
<label class="lyrics-action" for="lrc-file">Import .LRC<input type="file" id="lrc-file" accept=".lrc,text/plain"></label>
<button class="lyrics-action" id="lyrics-play" type="button">▶ Play</button>
<button class="lyrics-action" id="lyrics-skip" type="button">Skip ↠</button>
</div>
<span class="lyrics-note">Synced to YouTube playback</span>
</div>
</div>

<script>
history.replaceState(null,"",location.pathname+location.hash);
const DISCORD_ID="1516912322512158875";
const avatar=document.getElementById("discord-avatar"),nameEl=document.getElementById("discord-name"),statusEl=document.getElementById("discord-status"),dot=document.getElementById("presence-dot");
let socket=null,heartbeat=null,retry=null,closed=false;
function setStatus(s){statusEl.textContent=({online:"Online",idle:"Idle",dnd:"Do Not Disturb",offline:"Offline"})[s]||"Offline";dot.className="presence "+(s||"offline")}
function render(data){if(!data)return;const user=data.discord_user||{};nameEl.textContent=user.global_name||user.display_name||user.username||"Discord user";if(user.avatar){const ext=user.avatar.startsWith("a_")?"gif":"webp";avatar.src="https://cdn.discordapp.com/avatars/"+DISCORD_ID+"/"+user.avatar+"."+ext+"?size=256"}else if(user.id){avatar.src="https://cdn.discordapp.com/embed/avatars/"+(Number(user.discriminator||0)%5)+".png"}setStatus(data.discord_status)}
function connect(){if(closed)return;socket=new WebSocket("wss://api.lanyard.rest/socket");socket.addEventListener("message",event=>{let p;try{p=JSON.parse(event.data)}catch{return}if(p.op===1&&p.d){if(heartbeat)clearInterval(heartbeat);heartbeat=setInterval(()=>{if(socket&&socket.readyState===WebSocket.OPEN)socket.send(JSON.stringify({op:3}))},p.d.heartbeat_interval);socket.send(JSON.stringify({op:2,d:{subscribe_to_id:DISCORD_ID}}))}if(p.op===0&&p.d)render(p.d)});socket.addEventListener("close",()=>{if(heartbeat)clearInterval(heartbeat);setStatus("offline");if(!closed)retry=setTimeout(connect,5000)});socket.addEventListener("error",()=>{if(socket&&socket.readyState===WebSocket.OPEN)socket.close()})}
connect();window.addEventListener("pagehide",()=>{closed=true;if(heartbeat)clearInterval(heartbeat);if(retry)clearTimeout(retry);if(socket)socket.close()});
const canvas=document.getElementById("snow"),ctx=canvas.getContext("2d",{alpha:true});let flakes=[],w=0,h=0,raf=0;
function resize(){const d=Math.min(devicePixelRatio||1,1.5);w=innerWidth;h=innerHeight;canvas.width=Math.round(w*d);canvas.height=Math.round(h*d);ctx.setTransform(d,0,0,d,0,0);flakes=Array.from({length:Math.min(48,Math.max(22,Math.round(w/18)))},()=>({x:Math.random()*w,y:Math.random()*h,r:.7+Math.random()*1.7,v:.35+Math.random()*.75,dr:(Math.random()-.5)*.35,a:.25+Math.random()*.48}))}
function snow(){ctx.clearRect(0,0,w,h);for(const f of flakes){ctx.beginPath();ctx.fillStyle="rgba(235,240,255,"+f.a+")";ctx.arc(f.x,f.y,f.r,0,Math.PI*2);ctx.fill();f.y+=f.v;f.x+=f.dr;if(f.y>h+4){f.y=-4;f.x=Math.random()*w}if(f.x<-4)f.x=w+4;if(f.x>w+4)f.x=-4}raf=requestAnimationFrame(snow)}
if(!matchMedia("(prefers-reduced-motion: reduce)").matches){resize();snow();addEventListener("resize",resize,{passive:true});document.addEventListener("visibilitychange",()=>{if(document.hidden)cancelAnimationFrame(raf);else snow()})}

const MUSIC_TRACKS=[
 {title:"ski slopes",artist:"Lex Amarni",id:"H-GBVPldA6U"},
 {title:"Godzilla (feat. Juice WRLD)",artist:"Eminem",id:"3qFvCPmee8U"},
 {title:"Monëy so big",artist:"Yeat",id:"w1GBTgxIvcY"},
 {title:"YOSEMITE",artist:"Travis Scott",id:"ykMHDKB0-1o"}
];
let musicIndex=0,ytPlayer=null,ytPlayerReady=false,ytApiPromise=null,ytPendingPlay=false,musicPlaying=false,lyricsData=[],activeLyric=-1,activeLyricsTrack=-1;
const musicShell=document.getElementById("music-shell");
const musicIsland=document.getElementById("music-island");
const musicPanel=document.getElementById("music-panel");
const musicPlay=document.getElementById("music-play");
const musicState=document.getElementById("music-state");
const musicQueue=document.getElementById("music-queue");
const lyricScreen=document.getElementById("lyrics-screen");
const lyricLines=document.getElementById("lyrics-lines");
const lyricEmpty=document.getElementById("lyrics-empty");
const lrcInput=document.getElementById("lrc-file");
function trackNow(){return MUSIC_TRACKS[musicIndex]}
function ytThumb(track){return "https://i.ytimg.com/vi/"+track.id+"/hqdefault.jpg"}
function renderMusicTrack(){
 const track=trackNow(),thumb=ytThumb(track);
 document.getElementById("music-island-art").src=thumb;
 document.getElementById("music-island-title").textContent=track.title;
 document.getElementById("music-island-artist").textContent=track.artist;
 document.getElementById("youtube-music-link").href="https://music.youtube.com/watch?v="+track.id;
 document.getElementById("lyrics-backdrop").src=thumb;
 document.getElementById("lyrics-cover").src=thumb;
 document.getElementById("lyrics-title").textContent=track.title;
 document.getElementById("lyrics-artist").textContent=track.artist;
 Array.from(musicQueue.children).forEach(function(item,index){item.classList.toggle("active",index===musicIndex)});
 loadSavedLyrics();
}
function buildMusicQueue(){
 MUSIC_TRACKS.forEach(function(track,index){
  const item=document.createElement("button");item.type="button";item.className="queue-item";item.dataset.index=String(index);
  const cover=document.createElement("img");cover.className="queue-cover";cover.src=ytThumb(track);cover.alt="";
  const copy=document.createElement("span");copy.className="queue-copy";copy.textContent=track.title;
  const artist=document.createElement("span");artist.className="queue-artist";artist.textContent=track.artist;copy.appendChild(artist);
  const position=document.createElement("span");position.className="queue-index";position.textContent=String(index+1).padStart(2,"0");
  item.append(cover,copy,position);
  item.addEventListener("click",function(){selectTrack(index,true)});
  musicQueue.appendChild(item);
 });
}
function setMusicPlaying(value){
 musicPlaying=!!value;musicShell.classList.toggle("is-playing",musicPlaying);
 musicPlay.textContent=musicPlaying?"Ⅱ":"▶";musicPlay.setAttribute("aria-label",musicPlaying?"Pause":"Play");
 document.getElementById("lyrics-play").textContent=musicPlaying?"Ⅱ Pause":"▶ Play";
}
function openMusicPanel(){
 const open=musicPanel.hidden;
 musicPanel.hidden=!open;musicIsland.setAttribute("aria-expanded",String(open));
 if(open)ensureYoutubePlayer();
}
musicIsland.addEventListener("click",openMusicPanel);
document.addEventListener("pointerdown",function(event){
 if(!musicPanel.hidden&&!musicShell.contains(event.target)){musicPanel.hidden=true;musicIsland.setAttribute("aria-expanded","false")}
});
function ensureYoutubePlayer(){
 if(ytPlayer){return}
 function createPlayer(){
  if(ytPlayer)return;
  ytPlayer=new YT.Player("youtube-player",{
   width:"100%",height:"210",videoId:trackNow().id,
   playerVars:{autoplay:0,controls:1,playsinline:1,rel:0,modestbranding:1,enablejsapi:1,origin:window.location.origin,cc_load_policy:1},
   events:{
    onReady:function(event){ytPlayerReady=true;if(ytPendingPlay){ytPendingPlay=false;event.target.playVideo()}},
    onStateChange:function(event){
     if(event.data===YT.PlayerState.PLAYING){setMusicPlaying(true);musicState.textContent="Playing"}
     else if(event.data===YT.PlayerState.PAUSED){setMusicPlaying(false);musicState.textContent="Paused"}
     else if(event.data===YT.PlayerState.ENDED){setMusicPlaying(false);playNextTrack(true)}
     else if(event.data===YT.PlayerState.CUED){setMusicPlaying(false)}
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
 musicPanel.hidden=false;musicIsland.setAttribute("aria-expanded","true");
 ytPendingPlay=true;ensureYoutubePlayer();
 if(ytPlayer&&ytPlayerReady){ytPendingPlay=false;ytPlayer.playVideo()}
}
function pauseCurrent(){if(ytPlayer&&ytPlayerReady)ytPlayer.pauseVideo()}
function toggleMusic(){if(musicPlaying)pauseCurrent();else playCurrent()}
musicPlay.addEventListener("click",toggleMusic);
document.getElementById("lyrics-play").addEventListener("click",toggleMusic);
function selectTrack(index,autoplay){
 if(index<0||index>=MUSIC_TRACKS.length)return;
 musicIndex=index;renderMusicTrack();musicState.textContent=autoplay?"Loading track…":"Ready · tap play";
 if(ytPlayer&&ytPlayerReady){
  if(autoplay)ytPlayer.loadVideoById(trackNow().id);
  else ytPlayer.cueVideoById(trackNow().id);
 }else if(autoplay){ytPendingPlay=true;ensureYoutubePlayer()}
}
function playNextTrack(fromEnd){
 if(musicIndex>=MUSIC_TRACKS.length-1){
  if(ytPlayer&&ytPlayerReady)ytPlayer.stopVideo();
  setMusicPlaying(false);musicState.textContent="Queue finished";
  return;
 }
 selectTrack(musicIndex+1,true);
}
function skipCurrent(){playNextTrack(false)}
document.getElementById("music-next").addEventListener("click",skipCurrent);
document.getElementById("lyrics-skip").addEventListener("click",skipCurrent);
document.getElementById("music-previous").addEventListener("click",function(){
 if(ytPlayer&&ytPlayerReady&&ytPlayer.getCurrentTime()>3){ytPlayer.seekTo(0,true);return}
 if(musicIndex>0)selectTrack(musicIndex-1,true);
 else if(ytPlayer&&ytPlayerReady)ytPlayer.seekTo(0,true);
});
document.getElementById("lyrics-open").addEventListener("click",function(){lyricScreen.hidden=false;renderLyrics()});
document.getElementById("lyrics-close").addEventListener("click",function(){lyricScreen.hidden=true});
document.addEventListener("keydown",function(event){if(event.key==="Escape"){lyricScreen.hidden=true;musicPanel.hidden=true;musicIsland.setAttribute("aria-expanded","false")}});
function parseLrc(text){
 const parsed=[];
 text.split(/\r?\n/).forEach(function(line){
  const times=Array.from(line.matchAll(/\[(\d{1,2}):(\d{2})(?:[.,](\d{1,3}))?\]/g));
  const lyric=line.replace(/\[[^\]]+\]/g,"").trim();
  if(!lyric)return;
  times.forEach(function(match){
   const fraction=(match[3]||"0").padEnd(3,"0");
   const seconds=Number(match[1])*60+Number(match[2])+Number(fraction)/1000;
   parsed.push({time:seconds,text:lyric});
  });
 });
 return parsed.sort(function(a,b){return a.time-b.time});
}
function lyricStorageKey(){return "431tf:lyrics:"+trackNow().id}
function loadSavedLyrics(){
 lyricsData=[];activeLyric=-1;activeLyricsTrack=musicIndex;
 try{const raw=localStorage.getItem(lyricStorageKey());if(raw)lyricsData=JSON.parse(raw)||[]}catch(error){lyricsData=[]}
 renderLyrics();
}
lrcInput.addEventListener("change",async function(){
 const file=lrcInput.files&&lrcInput.files[0];if(!file)return;
 if(file.size>262144){musicState.textContent="LRC file is too large";lrcInput.value="";return}
 try{
  const parsed=parseLrc(await file.text());
  if(!parsed.length){musicState.textContent="No timestamped lines found in that LRC file";return}
  lyricsData=parsed;localStorage.setItem(lyricStorageKey(),JSON.stringify(parsed));
  activeLyric=-1;renderLyrics();musicState.textContent="Lyrics saved for "+trackNow().title;
 }catch(error){musicState.textContent="Could not read that LRC file"}
 lrcInput.value="";
});
function renderLyrics(){
 lyricEmpty.hidden=lyricsData.length>0;lyricLines.hidden=lyricsData.length===0;
 if(!lyricsData.length){lyricLines.replaceChildren();return}
 const center=activeLyric<0?0:activeLyric;
 lyricLines.replaceChildren();
 for(let offset=-2;offset<=2;offset++){
  const index=center+offset,line=document.createElement("div");
  line.className="lyric-line "+(offset===0?"is-active":offset<0?"is-before":"is-after");
  line.textContent=index>=0&&index<lyricsData.length?lyricsData[index].text:" ";
  lyricLines.appendChild(line);
 }
}
function syncLyrics(){
 if(!lyricScreen.hidden&&ytPlayer&&ytPlayerReady&&lyricsData.length){
  const time=ytPlayer.getCurrentTime?ytPlayer.getCurrentTime():0;
  let found=-1;
  for(let i=0;i<lyricsData.length;i++){if(lyricsData[i].time<=time)found=i;else break}
  if(found!==activeLyric){activeLyric=found;renderLyrics()}
 }
}
setInterval(syncLyrics,250);
document.getElementById("lyrics-open").addEventListener("click",function(){musicPanel.hidden=true;musicIsland.setAttribute("aria-expanded","false")});
buildMusicQueue();renderMusicTrack();

</script>
</body></html>"###;
