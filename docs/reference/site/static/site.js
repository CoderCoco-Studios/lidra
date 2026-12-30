// The Lidra documentation site. Pages are HTML fragments under pages/, listed in nav.json.
// The address is #route or #route--section, in letters, digits, hyphens and underscores only.
(function () {
  var nav = [], byRoute = {}, order = [], search = null, picked = -1;
  var main = document.getElementById('main'), side = document.getElementById('nav'),
      toc = document.getElementById('toc'), q = document.getElementById('q'),
      results = document.getElementById('results'), menu = document.getElementById('menu');

  function el(tag, attrs, text) {
    var node = document.createElement(tag);
    for (var key in attrs || {}) node.setAttribute(key, attrs[key]);
    if (text != null) node.textContent = text;
    return node;
  }

  function where() {
    var hash = decodeURIComponent(location.hash.slice(1));
    var cut = hash.indexOf('--');
    return cut < 0 ? { route: hash, part: '' } : { route: hash.slice(0, cut), part: hash.slice(cut + 2) };
  }

  function drawNav() {
    nav.forEach(function (section) {
      var box = el('details'), list = el('ul');
      box.appendChild(el('summary', {}, section.title));
      section.pages.forEach(function (page) {
        var item = el('li');
        item.appendChild(el('a', { href: '#' + page.route, 'data-route': page.route }, page.title));
        list.appendChild(item);
      });
      box.appendChild(list);
      side.appendChild(box);
    });
  }

  function markNav(route) {
    side.querySelectorAll('a').forEach(function (link) {
      var on = link.getAttribute('data-route') === route;
      link.classList.toggle('on', on);
      if (on) { link.closest('details').open = true; link.scrollIntoView({ block: 'nearest' }); }
    });
    if (!route) side.querySelector('details').open = true;
  }

  function home() {
    var box = el('div', { class: 'home' });
    box.appendChild(el('p', { class: 'eyebrow' }, 'Version 0.2.0'));
    box.appendChild(el('h1', {}, 'Lidra documentation'));
    box.appendChild(el('p', { class: 'lead' }, 'Lidra is a small typed language, written and read mainly by AI agents, in which the reason for the code is part of the code. It compiles to native programs and to WebAssembly, calls libraries from six other languages as they are, and can be called from them.'));
    var starts = el('div', { class: 'starts' });
    [['start-overview', 'What is Lidra', 'first'], ['start-install', 'Install'], ['start-tour', 'Take the tour'],
     ['guide-intent', 'Read about intent'], ['reference-grammar', 'The grammar'], ['library-index', 'Standard library']]
      .forEach(function (s) { starts.appendChild(el('a', { href: '#' + s[0], class: s[2] || '' }, s[1])); });
    box.appendChild(starts);
    var map = el('div', { class: 'map' });
    nav.forEach(function (section) {
      var part = el('section'), list = el('ul');
      part.appendChild(el('h2', {}, section.title));
      part.appendChild(el('p', { class: 'count' }, section.pages.length + ' pages'));
      section.pages.forEach(function (page) {
        var item = el('li');
        item.appendChild(el('a', { href: '#' + page.route }, page.title));
        list.appendChild(item);
      });
      part.appendChild(list);
      map.appendChild(part);
    });
    box.appendChild(map);
    main.replaceChildren(box);
    toc.replaceChildren();
    window.scrollTo(0, 0);
  }

  function show() {
    var at = where(), page = byRoute[at.route];
    side.classList.remove('open'); menu.setAttribute('aria-expanded', 'false');
    markNav(page ? page.route : '');
    if (!page) { home(); return; }
    if (main.getAttribute('data-route') === page.route) { jump(at.part); return; }
    fetch('pages/' + page.route + '.html').then(function (answer) {
      if (!answer.ok) throw new Error('missing');
      return answer.text();
    }).then(function (body) {
      var article = el('article');
      article.appendChild(el('p', { class: 'eyebrow' }, page.section));
      article.appendChild(el('h1', {}, page.title));
      article.appendChild(el('p', { class: 'summary' }, page.summary));
      article.appendChild(el('p', { class: 'meta' }, 'About ' + page.minutes + ' min to read'));
      var text = el('div');
      text.innerHTML = body;   // built from the repository's own Markdown by site/build.py
      article.appendChild(text);
      var turn = el('div', { class: 'turn' }), index = order.indexOf(page.route);
      [[index - 1, 'Previous', ''], [index + 1, 'Next', 'next']].forEach(function (way) {
        var other = byRoute[order[way[0]]];
        if (!other) return;
        var link = el('a', { href: '#' + other.route, class: way[2] });
        link.appendChild(el('small', {}, way[1]));
        link.appendChild(document.createTextNode(other.title));
        turn.appendChild(link);
      });
      article.appendChild(turn);
      main.replaceChildren(article);
      main.setAttribute('data-route', page.route);
      toc.replaceChildren();
      if (page.toc.length > 1) {
        toc.appendChild(el('p', {}, 'On this page'));
        page.toc.forEach(function (h) { toc.appendChild(el('a', { href: '#' + page.route + '--' + h.id }, h.text)); });
      }
      jump(at.part);
    }).catch(function () {
      main.replaceChildren(el('p', { class: 'loading' }, 'This page could not be loaded. Choose another from the list of pages.'));
    });
  }

  function jump(part) {
    var target = part && document.getElementById(part);
    if (target) target.scrollIntoView(); else window.scrollTo(0, 0);
  }

  function loadSearch() {
    if (search) return Promise.resolve(search);
    return fetch('search.json').then(function (a) { return a.json(); }).then(function (rows) {
      search = rows.map(function (r) { return { r: r, low: (r[3] + ' ' + r[4]).toLowerCase(), head: (r[2] + ' ' + r[3]).toLowerCase() }; });
      return search;
    });
  }

  function find() {
    var words = q.value.toLowerCase().split(/\s+/).filter(Boolean);
    if (!words.length) { results.hidden = true; return; }
    loadSearch().then(function (rows) {
      var found = [];
      rows.forEach(function (row) {
        var score = 0;
        for (var i = 0; i < words.length; i++) {
          var w = words[i];
          if (row.head.indexOf(w) >= 0) score += row.r[3].toLowerCase() === w || row.r[2].toLowerCase() === w ? 30 : 10;
          else if (row.low.indexOf(w) >= 0) score += 1;
          else return;
        }
        if (!row.r[1]) score += 3;
        found.push([score, row.r]);
      });
      found.sort(function (a, b) { return b[0] - a[0]; });
      results.replaceChildren();
      picked = -1;
      if (!found.length) results.appendChild(el('p', {}, 'Nothing found for these words.'));
      found.slice(0, 40).forEach(function (hit) {
        var r = hit[1], link = el('a', { href: '#' + r[0] + (r[1] ? '--' + r[1] : '') });
        link.appendChild(el('span', { class: 'where' }, byRoute[r[0]].section + ' / ' + r[2]));
        link.appendChild(el('span', { class: 'what' }, r[3] ? ' ' + r[3] : ''));
        var text = r[4], spot = text.toLowerCase().indexOf(words[0]);
        link.appendChild(el('span', { class: 'snip' }, (spot > 60 ? '... ' : '') + text.slice(Math.max(0, spot - 60), spot + 160)));
        results.appendChild(link);
      });
      results.hidden = false;
    }).catch(function () {
      results.replaceChildren(el('p', {}, 'The search list could not be loaded.'));
      results.hidden = false;
    });
  }

  q.addEventListener('input', find);
  q.addEventListener('focus', function () { loadSearch().catch(function () {}); if (q.value) find(); });
  q.addEventListener('keydown', function (event) {
    var links = results.querySelectorAll('a');
    if (event.key === 'ArrowDown' || event.key === 'ArrowUp') {
      event.preventDefault();
      picked = Math.max(0, Math.min(links.length - 1, picked + (event.key === 'ArrowDown' ? 1 : -1)));
      links.forEach(function (l, i) { l.classList.toggle('on', i === picked); });
      if (links[picked]) links[picked].scrollIntoView({ block: 'nearest' });
    } else if (event.key === 'Enter' && links.length) {
      location.hash = (links[Math.max(0, picked)]).getAttribute('href');
      results.hidden = true; q.blur();
    } else if (event.key === 'Escape') { results.hidden = true; q.blur(); }
  });
  document.addEventListener('click', function (event) {
    var copy = event.target.closest('.copy');
    if (copy) {
      var code = copy.closest('.code').querySelector('code').textContent;
      try {
        navigator.clipboard.writeText(code).then(function () {
          copy.textContent = 'Copied'; setTimeout(function () { copy.textContent = 'Copy'; }, 1500);
        }, function () { copy.textContent = 'Select the text to copy'; });
      } catch (e) { copy.textContent = 'Select the text to copy'; }
      return;
    }
    if (!event.target.closest('.search')) results.hidden = true;
    else if (event.target.closest('.results a')) results.hidden = true;
    if (event.target.closest('.side a')) side.classList.remove('open');
  });
  document.addEventListener('keydown', function (event) {
    if (event.key === '/' && document.activeElement !== q) { event.preventDefault(); q.focus(); }
  });
  menu.addEventListener('click', function () {
    var open = side.classList.toggle('open');
    menu.setAttribute('aria-expanded', String(open));
  });
  window.addEventListener('hashchange', show);

  fetch('nav.json').then(function (a) { return a.json(); }).then(function (data) {
    nav = data;
    nav.forEach(function (section) {
      section.pages.forEach(function (page) { page.section = section.title; byRoute[page.route] = page; order.push(page.route); });
    });
    drawNav();
    show();
  }).catch(function () {
    main.replaceChildren(el('p', { class: 'loading' }, 'The list of pages could not be loaded. Reload the page to try again.'));
  });
})();
