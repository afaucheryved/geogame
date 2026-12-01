const scene = document.getElementById('terminal-image');
const stage = scene.parentElement;
const canvas = document.getElementById('terminal-animation');
const context = canvas.getContext('2d');
const toggle = document.getElementById('train-toggle');
const status = document.getElementById('train-status');

const quay = { x: 223, name: 'Terminal portuaire' };
const shaft = { x: 76, name: 'Puits de mine' };
const quarry = { x: 10, name: 'Mine à ciel ouvert' };
const route = [quay, shaft, quarry, shaft];
const pause = 1.35;
const trainY = 100;
const engineOffset = 72;
const railPatchY = 79;

const legs = route.map((from, index) => {
  const to = route[(index + 1) % route.length];
  const travel = Math.abs(to.x - from.x) / 22;
  return { from, to, travel, duration: pause + travel };
});
const cycle = legs.reduce((length, leg) => length + leg.duration, 0);

let frame;
let start;
let assets;

function fitPixels() {
  const box = getComputedStyle(stage);
  const width = stage.clientWidth - parseFloat(box.paddingLeft) - parseFloat(box.paddingRight);
  const factor = Math.max(1, Math.min(3, Math.floor(width / scene.naturalWidth)));
  stage.style.setProperty('--scene-width', scene.naturalWidth * factor + 'px');
  document.getElementById('zoom').textContent = 'Aperçu ' + factor + '×.';
}

new ResizeObserver(() => {
  if (scene.naturalWidth) fitPixels();
}).observe(stage);
scene.addEventListener('load', fitPixels);

function loadImage(url) {
  return new Promise((resolve, reject) => {
    const image = new Image();
    image.onload = () => resolve(image);
    image.onerror = reject;
    image.src = url;
  });
}

function position(leg, time) {
  const fraction = Math.max(0, Math.min(1, (time - pause) / leg.travel));
  const eased = fraction * fraction * (3 - 2 * fraction);
  return Math.round(leg.from.x + (leg.to.x - leg.from.x) * eased);
}

function steamCluster(x, y, age, seed) {
  const alpha = (1 - age) ** 1.75;
  if (alpha <= 0) return;
  context.fillStyle = 'rgba(242, 245, 241, ' + alpha * .69 + ')';
  context.fillRect(x, y, 2 + Number(age > .35), 1);
  context.fillRect(x + 1, y - 1, 2, 1);
  if (age > .25) {
    context.fillStyle = 'rgba(242, 245, 241, ' + alpha * .27 + ')';
    context.fillRect(x - 1, y + seed % 2, 2, 1);
    context.fillRect(x + 3, y - seed % 2, 1, 1);
  }
}

// Each cylinder jet stays where it was emitted while the locomotive moves on.
function drawCylinderJets(leg, time, near) {
  for (const event of [pause - .1, pause + leg.travel - .55]) {
    for (let seed = 0; seed < 7; seed++) {
      const emission = event + seed * .085;
      const age = (time - emission) / .86;
      if (age < 0 || age >= 1) continue;
      const x = position(leg, emission) + engineOffset + 9
        + Math.round((near ? -2 : 3) * age + (seed % 3 - 1) * 2 * age);
      const y = trainY + (near ? 7 : 3) + Math.round((near ? 6 : -6) * age);
      steamCluster(x, y, age, seed);
    }
  }
}

function drawChimney(leg, time) {
  for (let seed = 0; seed < 6; seed++) {
    const age = (time + seed * .23) % 1.38 / 1.38;
    const x = position(leg, time - age) + engineOffset + 10 + Math.round(age * 5);
    const y = trainY - Math.round(1 + age * 10) + seed % 2;
    steamCluster(x, y, age, seed);
  }
}

function setStatus(message) {
  if (status.textContent !== message) status.textContent = message;
}

function tick(timestamp) {
  start ??= timestamp;
  let time = (timestamp - start) / 1000 % cycle;
  let index = 0;
  while (time >= legs[index].duration && index < legs.length - 1) {
    time -= legs[index++].duration;
  }
  const leg = legs[index];
  const previous = legs[(index + legs.length - 1) % legs.length];
  const x = position(leg, time);

  context.clearRect(0, 0, canvas.width, canvas.height);
  context.drawImage(scene, 0, 0);
  context.clearRect(quay.x, railPatchY, assets.track.width, assets.track.height);
  context.drawImage(assets.track, quay.x, railPatchY);
  drawCylinderJets(previous, previous.duration + time, false);
  drawCylinderJets(leg, time, false);
  for (let i = 0; i < 8; i++) {
    context.drawImage(i < 3 ? assets.covered : assets.coal, x + i * 9, trainY);
  }
  context.drawImage(assets.engine, x + engineOffset, trainY);
  drawCylinderJets(previous, previous.duration + time, true);
  drawCylinderJets(leg, time, true);
  drawChimney(leg, time);

  setStatus(time < pause ? 'À l’arrêt · ' + leg.from.name : 'En route · ' + leg.to.name);
  frame = requestAnimationFrame(tick);
}

toggle.addEventListener('click', async () => {
  if (frame !== undefined) {
    cancelAnimationFrame(frame);
    frame = undefined;
    start = undefined;
    stage.classList.remove('is-moving');
    toggle.textContent = 'Animer la desserte';
    toggle.setAttribute('aria-pressed', 'false');
    setStatus('À l’arrêt · Terminal portuaire');
    return;
  }
  toggle.disabled = true;
  try {
    if (!assets) {
      const [track, covered, coal, engine] = await Promise.all([
        loadImage('outils/terminal-voie-animation_1x.png'),
        loadImage('desserte/wagon-ferme-saline_1x.png'),
        loadImage('desserte/wagon-charbon-saline_1x.png'),
        loadImage('desserte/loco-saline_1x.png'),
      ]);
      assets = { track, covered, coal, engine };
    }
    await scene.decode();
    canvas.width = scene.naturalWidth;
    canvas.height = scene.naturalHeight;
    context.imageSmoothingEnabled = false;
    stage.classList.add('is-moving');
    toggle.textContent = 'Arrêter l’animation';
    toggle.setAttribute('aria-pressed', 'true');
    frame = requestAnimationFrame(tick);
  } catch {
    setStatus('Animation indisponible. Réessayer.');
  } finally {
    toggle.disabled = false;
  }
});
