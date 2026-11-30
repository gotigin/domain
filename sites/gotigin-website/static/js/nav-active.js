(function () {
  "use strict";
  try {
  var path = (location.pathname || "/").replace(/\/+$/, "") || "/";
  var map = {
    "/": "home",
    "/about": "about",
    "/privacy": "privacy",
    "/terms": "terms",
    "/cancellation": "cancellation",
    "/help": "help",
    "/support": "support",
    "/data-deletion": "deletion",
    "/cookies": "cookies",
    "/security": "security",
    "/account": "account"
  };
  var key = map[path];
  var links = document.querySelectorAll("#topnav a[data-nav]");
  if (key) {
    for (var i = 0; i < links.length; i++) {
      if (links[i].getAttribute("data-nav") === key) {
        links[i].classList.add("active");
        links[i].setAttribute("aria-current", "page");
      }
    }
  }

  var bar = document.getElementById("topbar");
  var toggle = document.getElementById("nav-toggle");
  var nav = document.getElementById("topnav");
  if (!bar || !toggle || !nav) return;

  // The legal pages are English. The account page is translated
  // (site-i18n.js): its toggle carries data-i18n, so a language change
  // repaints it — keep the key and its English in step with the state.
  function setOpen(open) {
    bar.classList.toggle("nav-open", open);
    toggle.setAttribute("aria-expanded", open ? "true" : "false");
    var key = open ? "close" : "menu";
    var english = open ? "Close" : "Menu";
    var translated = toggle.hasAttribute("data-i18n");
    if (translated) {
      toggle.setAttribute("data-i18n", key);
      toggle.setAttribute("data-i18n-en", english);
    }
    toggle.textContent =
      translated && typeof window.siteT === "function" ? window.siteT(key, english) : english;
  }

  toggle.addEventListener("click", function () {
    setOpen(!bar.classList.contains("nav-open"));
  });

  document.addEventListener("keydown", function (e) {
    if (e.key === "Escape") setOpen(false);
  });
  } catch (_) {}
})();
