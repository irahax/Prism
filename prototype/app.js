(() => {
  const $ = (id) => document.getElementById(id);
  const root = document.getElementById("appShell");
  const toast = $("toast");
  const defaults = {
    mode: "glass", accent: "#a51d32", warm: "#6b5e2e", base: "#171717",
    gradient: 8, opacity: 90, blur: 12, radius: 18, density: "cozy",
    position: "left", sidebar: true, motion: true, memorySaver: true,
    sleepTabs: true, reduceEffects: true
  };
  let settings = { ...defaults };
  let toastTimer;

  function notify(message) {
    toast.textContent = message;
    toast.classList.add("show");
    clearTimeout(toastTimer);
    toastTimer = setTimeout(() => toast.classList.remove("show"), 2200);
  }

  function apply() {
    root.dataset.mode = settings.mode;
    root.dataset.density = settings.density;
    root.dataset.tabPosition = settings.position;
    root.dataset.motion = settings.motion ? "on" : "off";
    document.documentElement.style.setProperty("--accent", settings.accent);
    document.documentElement.style.setProperty("--warm", settings.warm);
    document.documentElement.style.setProperty("--base", settings.base);
    document.documentElement.style.setProperty("--opacity", settings.opacity / 100);
    document.documentElement.style.setProperty("--blur", settings.blur + "px");
    document.documentElement.style.setProperty("--radius", settings.radius + "px");
    document.documentElement.style.setProperty("--tint-strength", (settings.gradient / 100).toFixed(2));
    $("accentSwatch").style.background = settings.accent;
    $("gradientValue").textContent = settings.gradient + "%";
    $("opacityValue").textContent = settings.opacity + "%";
    $("blurValue").textContent = settings.blur + " px";
    $("radiusValue").textContent = settings.radius + " px";
    $("blurRow").style.opacity = settings.mode === "solid" ? ".42" : "1";
    $("blurStrength").disabled = settings.mode === "solid";
    $("previewSidebar").style.display = settings.sidebar ? "flex" : "none";
    $("browserPreview").style.borderRadius = settings.radius + "px";
    document.querySelectorAll("[data-mode-choice]").forEach((button) => {
      button.classList.toggle("selected", button.dataset.modeChoice === settings.mode);
    });
    document.querySelectorAll("[data-density]").forEach((button) => {
      button.classList.toggle("chosen", button.dataset.density === settings.density);
    });
    document.querySelectorAll("[data-position]").forEach((button) => {
      button.classList.toggle("chosen", button.dataset.position === settings.position);
    });
    $("accentColor").value = settings.accent;
    $("warmColor").value = settings.warm;
    $("baseColor").value = settings.base;
    $("gradientStrength").value = settings.gradient;
    $("opacity").value = settings.opacity;
    $("blurStrength").value = settings.blur;
    $("radius").value = settings.radius;
    $("sidebarToggle").checked = settings.sidebar;
    $("motionToggle").checked = settings.motion;
    $("memorySaver").checked = settings.memorySaver;
    $("sleepTabs").checked = settings.sleepTabs;
    $("reduceEffects").checked = settings.reduceEffects;
    updateConfigSnippet();
  }

  function toml() {
    return `# Perism Browser preferences
# Safe to edit by hand. Never store passwords or secret tokens here.

[appearance]
mode = "${settings.mode}"
base = "${settings.base}"
accent = "${settings.accent}"
warm_tint = "${settings.warm}"
gradient_direction = "bottom-to-top"
gradient_strength = ${(settings.gradient / 100).toFixed(2)}
opacity = ${(settings.opacity / 100).toFixed(2)}
blur_strength = ${settings.blur}
corner_radius = ${settings.radius}

[layout]
tab_position = "${settings.position}"
sidebar_visible = ${settings.sidebar}
density = "${settings.density}"

[motion]
enabled = ${settings.motion}
reduced_motion = "system"

[performance]
memory_saver = ${settings.memorySaver}
sleep_background_tabs = ${settings.sleepTabs}
reduce_effects_on_battery = ${settings.reduceEffects}
hardware_acceleration = "auto"
`;
  }

  function updateConfigSnippet() {
    const snippet = $("configSnippet");
    const safe = toml().split("\n").slice(3, 10).join("\n");
    snippet.textContent = safe;
    snippet.style.whiteSpace = "pre-wrap";
  }

  function persist() {
    try { localStorage.setItem("perism-ui-settings", JSON.stringify(settings)); }
    catch (_) { /* Private browsing may disable storage; current session still works. */ }
  }

  function set(key, value) {
    settings[key] = value;
    apply();
    persist();
  }

  function bindRange(id, key) {
    $(id).addEventListener("input", (event) => set(key, Number(event.target.value)));
  }
  function bindColor(id, key) {
    $(id).addEventListener("input", (event) => set(key, event.target.value.toLowerCase()));
  }
  function bindToggle(id, key) {
    $(id).addEventListener("change", (event) => set(key, event.target.checked));
  }

  document.querySelectorAll("[data-mode-choice]").forEach((button) =>
    button.addEventListener("click", () => set("mode", button.dataset.modeChoice)));
  document.querySelectorAll("[data-density]").forEach((button) =>
    button.addEventListener("click", () => set("density", button.dataset.density)));
  document.querySelectorAll("[data-position]").forEach((button) =>
    button.addEventListener("click", () => set("position", button.dataset.position)));

  bindColor("accentColor", "accent");
  bindColor("warmColor", "warm");
  bindColor("baseColor", "base");
  bindRange("gradientStrength", "gradient");
  bindRange("opacity", "opacity");
  bindRange("blurStrength", "blur");
  bindRange("radius", "radius");
  bindToggle("sidebarToggle", "sidebar");
  bindToggle("motionToggle", "motion");
  bindToggle("memorySaver", "memorySaver");
  bindToggle("sleepTabs", "sleepTabs");
  bindToggle("reduceEffects", "reduceEffects");

  $("exportConfig").addEventListener("click", () => {
    const blob = new Blob([toml()], { type: "text/plain;charset=utf-8" });
    const url = URL.createObjectURL(blob);
    const anchor = document.createElement("a");
    anchor.href = url;
    anchor.download = "perism.toml";
    document.body.appendChild(anchor);
    anchor.click();
    anchor.remove();
    URL.revokeObjectURL(url);
    notify("Your perism.toml file is ready.");
  });

  $("resetConfig").addEventListener("click", () => {
    settings = { ...defaults };
    apply();
    persist();
    notify("Back to the Perism defaults.");
  });

  document.querySelectorAll("[data-page]").forEach((button) => {
    button.addEventListener("click", () => {
      document.querySelectorAll("[data-page]").forEach((item) => item.classList.remove("active"));
      button.classList.add("active");
      const label = button.textContent.trim();
      $("crumbCurrent").textContent = label;
      if (button.dataset.page !== "appearance") {
        notify(label + " settings are planned for the next UI milestone.");
        setTimeout(() => {
          document.querySelectorAll("[data-page]").forEach((item) => item.classList.toggle("active", item.dataset.page === "appearance"));
          $("crumbCurrent").textContent = "Appearance";
        }, 1200);
      }
    });
  });

  try {
    const saved = JSON.parse(localStorage.getItem("perism-ui-settings") || "null");
    if (saved && typeof saved === "object") {
      for (const key of Object.keys(defaults)) {
        if (Object.prototype.hasOwnProperty.call(saved, key) && typeof saved[key] === typeof defaults[key]) {
          settings[key] = saved[key];
        }
      }
    }
  } catch (_) { /* Start with defaults if stored settings are unavailable. */ }

  apply();
})();