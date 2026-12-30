  lens() {
    if (!/Chrome\//.test(navigator.userAgent)) return;
    const doc = (this.el && this.el.scroll ? this.el.scroll.getRootNode() : document);
    const draw = (n) => {
      const w = n.offsetWidth, h = n.offsetHeight; if (!w || !h || n.dataset.lens === w + 'x' + h) return;
      n.dataset.lens = w + 'x' + h;
      const r = Math.min(parseFloat(getComputedStyle(n).borderRadius) || 0, w / 2, h / 2), edge = Math.min(20, h / 3), c = document.createElement('canvas'); c.width = w; c.height = h;
      const g = c.getContext('2d'), im = g.createImageData(w, h);
      for (let y = 0, i = 0; y < h; y++) for (let x = 0; x < w; x++, i += 4) {
        const px = x + .5 - w / 2, py = y + .5 - h / 2, qx = Math.abs(px) - w / 2 + r, qy = Math.abs(py) - h / 2 + r;
        const out = qx > 0 && qy > 0, l = Math.hypot(qx, qy), d = r - (out ? l : Math.max(qx, qy));
        const nx = out ? qx / l : qx > qy ? 1 : 0, ny = out ? qy / l : qx > qy ? 0 : 1, m = d < 0 || d > edge ? 0 : Math.pow(1 - d / edge, 2);
        im.data[i] = 128 - 127 * nx * Math.sign(px) * m; im.data[i + 1] = 128 - 127 * ny * Math.sign(py) * m; im.data[i + 2] = 128; im.data[i + 3] = 255;
      }
      g.putImageData(im, 0, 0);
      const id = 'lens' + Math.random().toString(36).slice(2), box = document.createElement('div');
      box.innerHTML = '<svg width="0" height="0" aria-hidden="true" style="position:absolute"><filter id="' + id + '" x="0" y="0" width="' + w + '" height="' + h + '" filterUnits="userSpaceOnUse" color-interpolation-filters="sRGB"><feImage href="' + c.toDataURL() + '" x="0" y="0" width="' + w + '" height="' + h + '" preserveAspectRatio="none" result="m"/><feDisplacementMap in="SourceGraphic" in2="m" scale="56" xChannelSelector="R" yChannelSelector="G"/></filter></svg>';
      const svg = box.firstChild; n.closest('.app').appendChild(svg); n.style.setProperty('--lens', 'url(#' + id + ')'); n.style.backdropFilter = 'var(--lens) blur(var(--lb,3px)) saturate(1.9)'; n.style.setProperty('--lb', n.matches('.nav,.top') ? '4.5px' : '9px');
      if (n.lensSvg) n.lensSvg.remove(); n.lensSvg = svg;
    };
    this.seeSize = new ResizeObserver((list) => { clearTimeout(this.sizing); this.sizing = setTimeout(() => list.forEach((x) => draw(x.target)), 80); });
    doc.querySelectorAll('.lens').forEach((n) => { draw(n); this.seeSize.observe(n); });
  }
