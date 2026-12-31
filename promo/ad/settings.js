// The settings of Windows 11 in English with the default colors and nobody's name in them.
// The sizes and every step of the loading follow a recording of the real cold start, frame by frame at sixty a second.
(() => {
  const icon = name => `<img src="frames/icons/${name}.png">`;
  const g = (code, more = '') => `<i class="g" ${more}>&#x${code};</i>`;
  const menu = [['system', 'System'], ['bluetooth', 'Bluetooth &amp; devices'], ['network', 'Network &amp; internet'],
    ['personal', 'Personalization'], ['apps', 'Apps'], ['accounts', 'Accounts'], ['time', 'Time &amp; language'], ['gaming', 'Gaming'],
    ['access', 'Accessibility'], ['privacy', 'Privacy &amp; security'], ['update', 'Windows Update']];
  const card = (top, height, code, title, text, more = '') => `<div class="card" style="top:${top}px;height:${height}px">
    ${g(code)}<div><p>${title}</p><small>${text}</small></div>${more}${g('E76C', 'data-go')}</div>`;
  const system = [['E7F8', 'Display', 'Monitors, brightness, night light, display profile'], ['E767', 'Sound', 'Volume levels, output, input, sound devices'],
    ['EA8F', 'Notifications', 'Alerts from apps and system, do not disturb'], ['E5C4', 'Focus', 'Reduce distractions'],
    ['E7E8', 'Power', 'Screen and sleep, power mode, energy saver'], ['EDA2', 'Storage', 'Storage space, drives, configuration rules'],
    ['E72D', 'Nearby sharing', 'Discoverability, received files location'], ['E7C4', 'Multitasking', 'Snap windows, desktops, task switching'],
    ['EC7A', 'For developers', 'These settings are intended for development use only'],
    ['E930', 'Activation', 'Activation state, subscriptions, product key'], ['E90F', 'Troubleshoot', 'Recommended troubleshooters, preferences, history']];
  const devices = [['E749', 'Printers &amp; scanners', 'Preferences, troubleshoot'],
    ['E8EA', 'Mobile devices', 'Instantly access your mobile devices from your PC'], ['E722', 'Cameras', 'Connected cameras, default image settings'],
    ['E962', 'Mouse', 'Buttons, mouse pointer speed, scrolling'], ['EFA5', 'Touchpad', 'Taps, gestures, scrolling, zooming'],
    ['EDC6', 'Pen &amp; Windows Ink', 'Right-handed or left-handed, pen button shortcuts, handwriting']];

  const style = document.createElement('style');
  style.textContent = `
  @font-face { font-family: SettingsIcons; src: url(frames/icons/settings.ttf); }
  #win { position: absolute; left: 21px; top: 12px; width: 1038px; height: 992px; border-radius: 8px; overflow: hidden; background: #202020;
         box-shadow: 0 0 0 1px #39393b, 0 18px 36px #0009; color: #fff; font: 400 14px/20px 'Segoe UI Variable Text', 'Segoe UI', sans-serif; letter-spacing: 0; }
  #win * { box-sizing: border-box; }
  #win .abs, #win .card, #win nav a { position: absolute; }
  #win p { margin: 0; } #win b { font-weight: 600; }
  #win small { display: block; font-size: 12px; line-height: 16px; color: #cfcfd2; }
  #win .g { font: normal 20px/1 SettingsIcons, 'Segoe Fluent Icons'; }
  #win .mica { position: absolute; inset: 0; background: linear-gradient(120deg, #1d212b, #1c2433 55%, #1f222a); }
  #win nav a { left: 16px; width: 280px; height: 36px; border-radius: 4px; padding: 8px 0 0 44px; }
  #win nav img { position: absolute; left: 10px; top: 8px; width: 20px; height: 20px; }
  #win nav a.on { background: #ffffff0f; } #win nav a.over { background: #ffffff0a; }
  #win nav a.on::before { content: ''; position: absolute; left: 0; top: 10px; width: 3px; height: 16px; border-radius: 2px; background: #4cc2ff; }
  #win .card { left: 325px; width: 688px; border-radius: 4px; background: #ffffff0d; box-shadow: 0 0 0 1px #0000001a; display: flex; align-items: center; padding: 0 17px 0 18px; }
  #win .card > .g:first-child { width: 20px; margin-right: 20px; } #win .card > div { flex: 1; }
  #win .card > [data-go] { font-size: 12px; margin-left: 20px; }
  #win .tile { position: absolute; top: 113px; width: 218px; height: 221px; border-radius: 4px; background: #ffffff0d; box-shadow: 0 0 0 1px #0000001a; text-align: center; }
  #win .link { color: #99ebff; }
  #win .page { position: absolute; inset: 0; }`;
  document.head.append(style);

  document.getElementById('real').insertAdjacentHTML('afterbegin', `<div id="win"><div class="mica"></div>
    <div data-p="texts">
      <span class="abs" style="left:50px;top:17px;font-size:12px;line-height:16px">Settings</span>
      <div class="abs" id="find" style="left:261px;top:9px;width:516px;height:32px;border-radius:16px;background:#ffffff0f;padding:6px 0 0 41px;color:#cfcfd2;overflow:hidden">
        ${g('E721', 'style="position:absolute;left:13px;top:8px;font-size:15px;color:#fff"')}Find a setting<u class="abs" style="left:0;right:0;bottom:0;height:2px;background:#4cc2ff"></u></div>
      <div class="abs" style="left:88px;top:72px"><b>User</b><small style="color:#fff">Local Account</small></div>
      <div class="abs" id="title" style="left:323px;top:58px;font:600 28px/36px 'Segoe UI Variable Display','Segoe UI'"></div>
      <nav>${menu.map(([i, name], n) => `<a style="top:${144 + n * 40}px">${icon(i)}${name}</a>`).join('')}</nav>
    </div>
    <div data-p="back" class="abs" style="left:17px;top:17px">${g('E72B', 'style="font-size:15px"')}</div>
    <div data-p="face" class="abs" style="left:16px;top:58px;width:60px;height:60px;border-radius:50%;background:#f9f9f9;overflow:hidden">
      <u class="abs" style="left:20px;top:12px;width:20px;height:20px;border-radius:50%;background:#8b8b8b"></u>
      <u class="abs" style="left:16px;top:35px;width:28px;height:13px;border-radius:5px 5px 13px 13px;background:#8b8b8b"></u></div>
    <div class="page" data-p="system">
      <div class="abs" style="left:324px;top:124px;width:120px;height:68px;border-radius:5px;background:#000;padding:4px"><img data-p="wall" src="frames/icons/wallpaper.jpg" style="width:112px;height:60px;object-fit:cover;display:block"></div>
      <div class="abs" style="left:460px;top:132px"><b style="font-size:16px">My PC</b><p>Desktop</p><p class="link">Rename</p></div>
      <div class="abs" style="left:797px;top:138px"><img src="frames/icons/update.png" width="20"></div>
      <div class="abs" style="left:833px;top:130px"><b>Windows Update</b><small id="checked"></small></div>
      ${system.map((c, n) => card(224 + n * 72, 67, ...c)).join('')}
    </div>
    <div class="page" data-p="devices">
      <div class="tile" style="left:325px">${g('E712', 'style="position:absolute;right:17px;top:12px;font-size:16px"')}
        <img src="frames/icons/headset.png" style="position:absolute;left:85px;top:36px;width:48px">
        <div class="abs" style="left:0;right:0;top:105px"><b>Galaxy Buds2 Pro</b><p style="color:#cfcfd2"><u style="display:inline-block;width:6px;height:6px;border-radius:50%;background:#6ccb5f;margin:0 6px 2px 0"></u>Connected mic, audio</p>
        <p style="margin-top:8px">68%${g('EBA7', 'style="font-size:19px;vertical-align:-4px;margin-left:10px"')}</p></div></div>
      <div class="tile" style="left:549px">${g('E710', 'style="position:absolute;left:87px;top:75px;font-size:42px"')}<b class="abs" style="left:0;right:0;top:129px">Add device</b></div>
      <div class="card link" style="top:344px;height:35px;justify-content:center">View more devices</div>
      <div class="card" style="top:389px;height:68px">${g('E702')}<div><p>Bluetooth</p><small>Discoverable as "MY-PC"</small></div>On
        <u style="width:40px;height:20px;border-radius:10px;background:#4cc2ff;margin-left:20px;position:relative"><u class="abs" style="right:4px;top:4px;width:12px;height:12px;border-radius:50%;background:#000"></u></u></div>
      ${card(478, 79, 'E772', 'Devices', 'Mouse, keyboard, pen, audio, displays and docks, other devices',
        '<span style="background:#4cc2ff;color:#000;border-radius:4px;padding:6px 12px">Add device</span>')}
      ${devices.map((c, n) => card(562 + n * 72, 67, ...c)).join('')}
    </div>
    <img data-p="gear" src="frames/icons/gear.png" style="position:absolute;left:471px;top:448px;width:96px">
    <div data-p="buttons" class="abs" style="right:17px;top:12px;font-size:0">${['E921', 'E922', 'E8BB'].map(c => g(c, 'style="display:inline-block;font-size:10px;width:10px;margin-left:36px"')).join('')}</div>
  </div>`);

  const win = document.getElementById('win');
  const p = Object.fromEntries([...win.querySelectorAll('[data-p]')].map(el => [el.dataset.p, el]));
  const items = [...win.querySelectorAll('nav a')];
  const at = (list, n, after) => n < 0 ? list[0] : list[n] ?? after;
  const ramp = (n, from, to) => Math.min(1, Math.max(0, (n - from) / (to - from)));

  // What the recording shows in its frame n, the first one is 1.
  window.settingsFrame = (n, over) => {
    const second = n >= 123;
    win.style.opacity = n < 9 ? 0 : at([.4, .4, .7, .8, .95], n - 9, 1);
    win.style.transform = `scale(${at([.89, .89, .931, .945, .958, .968, .976, .983, .99, .994, .997], n - 9, 1)})`;
    p.gear.style.opacity = 1 - at([.05, .1, .2, .3, .5, .55, .6, .65, .75, .9], n - 46, 1) * (n >= 46);
    p.texts.style.opacity = n < 46 ? 0 : at([.2, .25, .3, .4, .75, .85, .9], n - 46, 1);
    for (const image of win.querySelectorAll('nav img')) image.style.opacity = n < 50 ? 0 : 1;
    p.back.style.opacity = second ? 1 : n < 46 ? 0 : .4 * p.texts.style.opacity;
    p.face.style.opacity = p.wall.style.opacity = n < 56 ? 0 : 1;
    p.mica.style.opacity = ramp(n, 54, 62);
    document.querySelector('#find u').style.opacity = n >= 56 && !second ? 1 : 0;
    document.getElementById('title').innerHTML = second ? 'Bluetooth &amp; devices' : 'System';
    document.getElementById('checked').textContent = n < 56 ? 'Checking for updates' : 'Last checked: 9 hours ago';
    items.forEach((item, i) => { item.className = i === +second ? 'on' : i === over ? 'over' : ''; });
    p.system.style.opacity = n < 53 ? 0 : n < 56 ? [.7, .85, .95][n - 53] : n < 128 ? 1 : at([.75, .6, .45, .3], n - 128, 0);
    p.system.style.transform = `translateY(${at([126, 76, 50, 25, 22, 11, 8, 4, 3, 2, 1], n - 53, 0)}px)`;
    p.devices.style.opacity = n < 132 ? 0 : at([.85, .95], n - 132, 1);
    p.devices.style.transform = `translateY(${at([130, 74, 47, 29, 22, 11, 7, 4, 2, 1], n - 132, 0)}px)`;
  };
  p.mica = win.querySelector('.mica');
})();
