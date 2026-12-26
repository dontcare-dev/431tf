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
</style>
</head>
<body>
<canvas id="snow" aria-hidden="true"></canvas>
<main class="page">
<header>
<a class="brand" href="/" aria-label="Aether home"><img src="/assets/aether-icon.webp" alt="Aether icon" width="36" height="36"><span>Aether</span></a>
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
</script>
</body></html>"###;
