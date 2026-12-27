(function () {
  const MAX_POINTS = 30;
  const cpuHistory = [];
  const ramHistory = [];

  function drawAreaChart(canvasId, data, strokeColor, fillTop, fillBottom) {
    const canvas = document.getElementById(canvasId);
    if (!canvas) return;

    const rect = canvas.getBoundingClientRect();
    if (rect.width === 0 || rect.height === 0) return;

    const dpr = window.devicePixelRatio || 1;
    const width = Math.round(rect.width * dpr);
    const height = Math.round(rect.height * dpr);

    if (canvas.width !== width || canvas.height !== height) {
      canvas.width = width;
      canvas.height = height;
    }

    const ctx = canvas.getContext("2d");
    ctx.setTransform(dpr, 0, 0, dpr, 0, 0);

    const w = rect.width;
    const h = rect.height;
    ctx.clearRect(0, 0, w, h);

    ctx.strokeStyle = "rgba(255, 255, 255, 0.06)";
    ctx.lineWidth = 1;
    for (let i = 1; i < 4; i++) {
      const y = (h / 4) * i;
      ctx.beginPath();
      ctx.moveTo(0, y);
      ctx.lineTo(w, y);
      ctx.stroke();
    }
    for (let i = 1; i < 6; i++) {
      const x = (w / 6) * i;
      ctx.beginPath();
      ctx.moveTo(x, 0);
      ctx.lineTo(x, h);
      ctx.stroke();
    }

    if (data.length < 2) return;

    const stepX = w / (MAX_POINTS - 1);
    const startX = w - (data.length - 1) * stepX;

    const points = data.map(function (val, idx) {
      const clamped = Math.max(0, Math.min(100, val));
      const x = startX + idx * stepX;
      const y = h - (clamped / 100) * (h - 6) - 3;
      return { x, y };
    });

    const grad = ctx.createLinearGradient(0, 0, 0, h);
    grad.addColorStop(0, fillTop);
    grad.addColorStop(1, fillBottom);

    ctx.beginPath();
    ctx.moveTo(points[0].x, h);
    points.forEach(function (p) {
      ctx.lineTo(p.x, p.y);
    });
    ctx.lineTo(points[points.length - 1].x, h);
    ctx.closePath();
    ctx.fillStyle = grad;
    ctx.fill();

    ctx.beginPath();
    points.forEach(function (p, i) {
      if (i === 0) ctx.moveTo(p.x, p.y);
      else ctx.lineTo(p.x, p.y);
    });
    ctx.strokeStyle = strokeColor;
    ctx.lineWidth = 2;
    ctx.lineJoin = "round";
    ctx.lineCap = "round";
    ctx.stroke();

    const last = points[points.length - 1];
    ctx.beginPath();
    ctx.arc(last.x - 1, last.y, 3, 0, Math.PI * 2);
    ctx.fillStyle = strokeColor;
    ctx.fill();
  }

  window.pushPerfCharts = function (cpu, ram) {
    if (cpuHistory.length === 0) {
      for (let i = 0; i < MAX_POINTS; i++) {
        cpuHistory.push(cpu);
        ramHistory.push(ram);
      }
    } else {
      cpuHistory.push(cpu);
      ramHistory.push(ram);
      if (cpuHistory.length > MAX_POINTS) cpuHistory.shift();
      if (ramHistory.length > MAX_POINTS) ramHistory.shift();
    }

    drawAreaChart(
      "cpu-chart",
      cpuHistory,
      "#a78bfa",
      "rgba(167, 139, 250, 0.34)",
      "rgba(167, 139, 250, 0.02)"
    );
    drawAreaChart(
      "ram-chart",
      ramHistory,
      "#60a5fa",
      "rgba(96, 165, 250, 0.30)",
      "rgba(96, 165, 250, 0.02)"
    );
  };

  window.addEventListener("resize", function () {
    if (cpuHistory.length > 1) {
      window.pushPerfCharts(
        cpuHistory[cpuHistory.length - 1],
        ramHistory[ramHistory.length - 1]
      );
    }
  });
})();
