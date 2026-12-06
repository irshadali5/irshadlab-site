(() => {
  const mobileToggle = document.getElementById('mobileToggle');
  const mobileDrawer = document.getElementById('mobileDrawer');

  if (mobileToggle && mobileDrawer) {
    mobileToggle.addEventListener('click', () => {
      const expanded = mobileToggle.getAttribute('aria-expanded') === 'true';
      mobileToggle.setAttribute('aria-expanded', String(!expanded));
      mobileDrawer.classList.toggle('open');
    });

    mobileDrawer.querySelectorAll('a').forEach((link) => {
      link.addEventListener('click', () => {
        mobileToggle.setAttribute('aria-expanded', 'false');
        mobileDrawer.classList.remove('open');
      });
    });
  }

  const tabs = document.querySelectorAll('.arch-tab');
  tabs.forEach((tab) => {
    tab.addEventListener('click', () => {
      tabs.forEach((t) => {
        t.classList.remove('active');
        t.setAttribute('aria-selected', 'false');
      });
      tab.classList.add('active');
      tab.setAttribute('aria-selected', 'true');
    });
  });

  const canvas = document.getElementById('meshCanvas');
  if (canvas instanceof HTMLCanvasElement) {
    const ctx = canvas.getContext('2d');
    if (ctx) {
      const reduceMotion = window.matchMedia('(prefers-reduced-motion: reduce)').matches;
      const width = canvas.width;
      const height = canvas.height;
      const nodes = [
        { x: 90, y: 110, vx: 0.25, vy: 0.18, mule: false },
        { x: 210, y: 75, vx: -0.2, vy: 0.22, mule: true },
        { x: 350, y: 105, vx: 0.18, vy: -0.15, mule: false },
        { x: 435, y: 195, vx: -0.22, vy: -0.18, mule: false },
        { x: 310, y: 270, vx: 0.15, vy: 0.24, mule: true },
        { x: 165, y: 295, vx: -0.16, vy: -0.2, mule: false },
        { x: 75, y: 225, vx: 0.2, vy: -0.12, mule: false },
        { x: 255, y: 185, vx: -0.12, vy: 0.14, mule: false },
      ];
      let packetProgress = 0;

      const draw = () => {
        ctx.clearRect(0, 0, width, height);
        if (!reduceMotion) {
          for (const n of nodes) {
            n.x += n.vx;
            n.y += n.vy;
            if (n.x < 36 || n.x > width - 36) n.vx *= -1;
            if (n.y < 36 || n.y > height - 36) n.vy *= -1;
          }
          packetProgress = (packetProgress + 0.012) % 1;
        }

        const maxDist = 175;
        for (let i = 0; i < nodes.length; i++) {
          for (let j = i + 1; j < nodes.length; j++) {
            const dist = Math.hypot(nodes[i].x - nodes[j].x, nodes[i].y - nodes[j].y);
            if (dist < maxDist) {
              const alpha = (1 - dist / maxDist) * 0.45;
              ctx.strokeStyle = `rgba(148, 163, 184, ${alpha.toFixed(3)})`;
              ctx.lineWidth = 1.2;
              ctx.beginPath();
              ctx.moveTo(nodes[i].x, nodes[i].y);
              ctx.lineTo(nodes[j].x, nodes[j].y);
              ctx.stroke();

              if ((i + j) % 5 === 0) {
                const px = nodes[i].x + (nodes[j].x - nodes[i].x) * packetProgress;
                const py = nodes[i].y + (nodes[j].y - nodes[i].y) * packetProgress;
                ctx.fillStyle = nodes[i].mule || nodes[j].mule ? '#8b5cf6' : '#00e5ff';
                ctx.beginPath();
                ctx.arc(px, py, 2.5, 0, Math.PI * 2);
                ctx.fill();
              }
            }
          }
        }

        for (const n of nodes) {
          ctx.beginPath();
          ctx.arc(n.x, n.y, n.mule ? 6.5 : 5, 0, Math.PI * 2);
          ctx.fillStyle = n.mule ? '#8b5cf6' : '#00e5ff';
          ctx.fill();

          ctx.beginPath();
          ctx.arc(n.x, n.y, n.mule ? 13 : 10, 0, Math.PI * 2);
          ctx.strokeStyle = n.mule ? 'rgba(139, 92, 246, 0.3)' : 'rgba(0, 229, 255, 0.25)';
          ctx.lineWidth = 1;
          ctx.stroke();
        }

        if (!reduceMotion) requestAnimationFrame(draw);
      };

      draw();
    }
  }
})();
