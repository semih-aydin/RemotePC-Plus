// Desktop Admin Control Center (RemotePC+)
// Spatial monitor visualizer, QR pairing, live telemetry, and settings management

const MOON_SVG = '<svg class="ui-icon" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="1.8" stroke-linecap="round" stroke-linejoin="round"><path d="M21 12.79A9 9 0 1 1 11.21 3 7 7 0 0 0 21 12.79z"/></svg>';
const SUN_SVG = '<svg class="ui-icon" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="1.8" stroke-linecap="round" stroke-linejoin="round"><circle cx="12" cy="12" r="4"/><path d="M12 2v2M12 20v2M4.93 4.93l1.41 1.41M17.66 17.66l1.41 1.41M2 12h2M20 12h2M6.34 17.66l-1.41 1.41M19.07 4.93l-1.41 1.41"/></svg>';
const CHECK_SVG = '<svg class="ui-icon-sm" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2.2" stroke-linecap="round" stroke-linejoin="round"><path d="M20 6L9 17l-5-5"/></svg>';
const COPY_SVG = '<svg class="ui-icon-sm" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="1.8" stroke-linecap="round" stroke-linejoin="round"><rect x="9" y="9" width="13" height="13" rx="2"/><path d="M5 15H4a2 2 0 0 1-2-2V4a2 2 0 0 1 2-2h9a2 2 0 0 1 2 2v1"/></svg>';

class AdminDashboard {
    constructor() {
        this.info = null;
        this.selectedMonId = 1;
        this.canvas = document.getElementById('monitor-canvas');
        this.ctx = this.canvas ? this.canvas.getContext('2d') : null;
        this.isEn = window.rpcLang === 'en';
        this.toastTimer = null;

        this.init();
    }

    t(tr, en) {
        return this.isEn ? en : tr;
    }

    async init() {
        this.initThemeToggle();
        await this.loadInfo();
        this.loadSelectedMonitorProfile();
        await this.loadQrCode();
        this.initEvents();
        this.initTestCanvas();

        window.addEventListener('resize', () => this.drawMonitorCanvas());
        setInterval(() => this.loadInfo(), 2000);
    }

    showToast(message, isError = false) {
        const toast = document.getElementById('admin-toast');
        if (!toast) return;
        toast.textContent = message;
        toast.classList.toggle('error', isError);
        toast.classList.add('show');
        clearTimeout(this.toastTimer);
        this.toastTimer = setTimeout(() => {
            toast.classList.remove('show');
        }, 2600);
    }

    initThemeToggle() {
        const btn = document.getElementById('admin-theme-toggle');
        const apply = (theme) => {
            if (theme === 'dark') {
                document.documentElement.setAttribute('data-theme', 'dark');
                if (btn) btn.innerHTML = SUN_SVG;
            } else {
                document.documentElement.removeAttribute('data-theme');
                if (btn) btn.innerHTML = MOON_SVG;
            }
            try { localStorage.setItem('rpc_theme', theme); } catch (e) {}
            this.drawMonitorCanvas();
        };
        apply(localStorage.getItem('rpc_theme') || 'light');
        if (btn) {
            btn.addEventListener('click', () => {
                const isDark = document.documentElement.getAttribute('data-theme') === 'dark';
                apply(isDark ? 'light' : 'dark');
            });
        }
    }

    async loadInfo() {
        try {
            const res = await fetch('/api/info');
            const data = await res.json();
            this.info = data;
            this.updateUi();
        } catch (e) {
            console.log('Failed to load info:', e);
        }
    }

    async loadQrCode() {
        const qrImg = document.getElementById('qr-image');
        const httpsLink = document.getElementById('https-link');
        const httpLink = document.getElementById('http-link');

        try {
            const resHttps = await fetch('/api/qr?https=true');
            const dataHttps = await resHttps.json();
            if (qrImg && dataHttps.qr) qrImg.src = dataHttps.qr;
            if (httpsLink && dataHttps.url) {
                httpsLink.href = dataHttps.url;
                httpsLink.textContent = dataHttps.url;
            }

            const resHttp = await fetch('/api/qr?https=false');
            const dataHttp = await resHttp.json();
            if (httpLink && dataHttp.url) {
                httpLink.href = dataHttp.url;
                httpLink.textContent = dataHttp.url;
            }
        } catch (e) {
            console.log('Failed to load QR:', e);
        }
    }

    initEvents() {
        const saveBtn = document.getElementById('save-settings-btn');
        if (saveBtn) {
            saveBtn.addEventListener('click', () => this.saveSettings());
        }

        const magToggle = document.getElementById('magnetism-enabled');
        if (magToggle) {
            magToggle.addEventListener('change', (e) => {
                const resGroup = document.getElementById('magnetism-options');
                if (resGroup) resGroup.style.display = e.target.checked ? 'flex' : 'none';
            });
        }

        const magRange = document.getElementById('magnetism-resistance');
        const magVal = document.getElementById('magnetism-resistance-val');
        if (magRange && magVal) {
            magRange.addEventListener('input', (e) => {
                magVal.textContent = `${e.target.value} px`;
            });
        }

        const pinToggle = document.getElementById('security-pin-enabled');
        if (pinToggle) {
            pinToggle.addEventListener('change', (e) => {
                const pinGroup = document.getElementById('security-pin-options');
                if (pinGroup) pinGroup.style.display = e.target.checked ? 'flex' : 'none';
            });
        }

        const monSelect = document.getElementById('monitor-select');
        if (monSelect) {
            monSelect.addEventListener('change', (e) => {
                this.selectedMonId = parseInt(e.target.value, 10);
                this.loadSelectedMonitorProfile();
            });
        }

        document.querySelectorAll('.copy-btn').forEach((btn) => {
            btn.addEventListener('click', async () => {
                const targetId = btn.getAttribute('data-copy-target');
                const link = targetId ? document.getElementById(targetId) : null;
                const text = link ? link.textContent.trim() : '';
                if (!text || text.endsWith('...')) return;
                try {
                    await navigator.clipboard.writeText(text);
                    btn.innerHTML = CHECK_SVG;
                    this.showToast(this.t('Bağlantı kopyalandı', 'URL copied to clipboard'));
                    setTimeout(() => { btn.innerHTML = COPY_SVG; }, 1400);
                } catch (e) {
                    this.showToast(this.t('Kopyalama başarısız', 'Copy failed'), true);
                }
            });
        });
    }

    updateUi() {
        if (!this.info) return;

        const clientCountEl = document.getElementById('connected-clients-count');
        if (clientCountEl) clientCountEl.textContent = this.info.clientsCount;

        const activeAppEl = document.getElementById('active-app-name');
        const activeContextEl = document.getElementById('active-context-badge');
        if (activeAppEl) {
            activeAppEl.textContent = this.info.context && this.info.context.processName
                ? `${this.info.context.processName} (${this.info.context.windowTitle})`
                : this.t('Masaüstü', 'Desktop');
        }
        if (activeContextEl && this.info.context) {
            activeContextEl.textContent = this.info.context.context.toUpperCase();
            activeContextEl.className = `badge badge-${this.info.context.context}`;
        }

        const monSelect = document.getElementById('monitor-select');
        if (monSelect && this.info.monitors) {
            const curVal = monSelect.value;
            monSelect.innerHTML = '';
            this.info.monitors.forEach((m) => {
                const opt = document.createElement('option');
                opt.value = m.id;
                const primaryTag = m.isPrimary ? this.t(' (Ana Ekran)', ' (Primary)') : '';
                opt.textContent = `${m.name} [${m.width}x${m.height}]${primaryTag}`;
                monSelect.appendChild(opt);
            });
            if (curVal) monSelect.value = curVal;
        }

        this.drawMonitorCanvas();
    }

    drawMonitorCanvas() {
        if (!this.ctx || !this.canvas || !this.info || !this.info.monitors || !this.info.monitors.length) return;

        const dpr = window.devicePixelRatio || 1;
        const rect = this.canvas.getBoundingClientRect();
        const w = Math.max(280, Math.round(rect.width || 600));
        const h = Math.max(140, Math.round(rect.height || 176));

        if (this.canvas.width !== Math.round(w * dpr) || this.canvas.height !== Math.round(h * dpr)) {
            this.canvas.width = Math.round(w * dpr);
            this.canvas.height = Math.round(h * dpr);
        }

        this.ctx.save();
        this.ctx.setTransform(dpr, 0, 0, dpr, 0, 0);
        this.ctx.clearRect(0, 0, w, h);

        let minX = Infinity, minY = Infinity, maxX = -Infinity, maxY = -Infinity;
        this.info.monitors.forEach((m) => {
            if (m.x < minX) minX = m.x;
            if (m.y < minY) minY = m.y;
            if (m.x + m.width > maxX) maxX = m.x + m.width;
            if (m.y + m.height > maxY) maxY = m.y + m.height;
        });

        const totalW = maxX - minX || 1920;
        const totalH = maxY - minY || 1080;

        const padding = 24;
        const scale = Math.min((w - padding * 2) / totalW, (h - padding * 2) / totalH);

        const offsetX = (w - totalW * scale) / 2;
        const offsetY = (h - totalH * scale) / 2;
        const isDark = document.documentElement.getAttribute('data-theme') === 'dark';

        // Draw secondary monitors first so primary monitor sits cleanly on top
        const ordered = [...this.info.monitors].sort((a, b) => Number(a.isPrimary) - Number(b.isPrimary));

        ordered.forEach((m) => {
            const drawX = offsetX + (m.x - minX) * scale;
            const drawY = offsetY + (m.y - minY) * scale;
            const drawW = Math.max(48, m.width * scale);
            const drawH = Math.max(36, m.height * scale);

            this.ctx.fillStyle = m.isPrimary
                ? (isDark ? '#1a2d42' : '#e6f1fc')
                : (isDark ? '#252528' : '#ffffff');
            this.ctx.strokeStyle = m.isPrimary
                ? (isDark ? '#0A84FF' : '#0071E3')
                : (isDark ? 'rgba(255, 255, 255, 0.22)' : 'rgba(0, 0, 0, 0.16)');
            this.ctx.lineWidth = m.isPrimary ? 1.75 : 1.25;

            this.ctx.beginPath();
            this.ctx.roundRect(drawX, drawY, drawW, drawH, 10);
            this.ctx.fill();
            this.ctx.stroke();

            this.ctx.fillStyle = isDark ? '#F5F5F7' : '#1D1D1F';
            this.ctx.font = '600 11.5px -apple-system, BlinkMacSystemFont, "Segoe UI", sans-serif';
            this.ctx.textAlign = 'center';
            this.ctx.textBaseline = 'middle';
            this.ctx.fillText(`${m.name}`, drawX + drawW / 2, drawY + drawH / 2 - 8, drawW - 12);

            this.ctx.fillStyle = isDark ? '#98989D' : '#6E6E73';
            this.ctx.font = '500 10px ui-monospace, "SF Mono", Consolas, monospace';
            this.ctx.fillText(`${m.width}×${m.height} · ${m.dpi || 1.5}x`, drawX + drawW / 2, drawY + drawH / 2 + 9, drawW - 12);
        });

        this.ctx.restore();
    }

    loadSelectedMonitorProfile() {
        if (!this.info || !this.info.settings) return;
        const profiles = this.info.settings.perMonitorProfiles || {};
        const prof = profiles[this.selectedMonId] || { dpi: 1.5, acceleration: 1.2 };

        const dpiInput = document.getElementById('monitor-dpi-input');
        const accelInput = document.getElementById('monitor-accel-input');

        if (dpiInput) dpiInput.value = prof.dpi || 1.5;
        if (accelInput) accelInput.value = prof.acceleration || 1.2;

        const mag = this.info.settings.boundaryMagnetism || { enabled: true, resistance: 15 };
        const magChk = document.getElementById('magnetism-enabled');
        const magRes = document.getElementById('magnetism-resistance');
        const magVal = document.getElementById('magnetism-resistance-val');
        const magOpt = document.getElementById('magnetism-options');
        const resValue = mag.resistance || 15;
        if (magChk) magChk.checked = mag.enabled !== false;
        if (magRes) magRes.value = resValue;
        if (magVal) magVal.textContent = `${resValue} px`;
        if (magOpt) magOpt.style.display = (mag.enabled !== false) ? 'flex' : 'none';

        const pinEnabled = !!(this.info.settings.security && this.info.settings.security.pinAuthEnabled);
        const pinVal = (this.info.settings.security && this.info.settings.security.pin) ? this.info.settings.security.pin : '1234';
        const pinChk = document.getElementById('security-pin-enabled');
        const pinInp = document.getElementById('security-pin-input');
        const pinGrp = document.getElementById('security-pin-options');
        if (pinChk) pinChk.checked = pinEnabled;
        if (pinInp) pinInp.value = pinVal;
        if (pinGrp) pinGrp.style.display = pinEnabled ? 'flex' : 'none';
    }

    async saveSettings() {
        const monDpi = parseFloat(document.getElementById('monitor-dpi-input').value) || 1.5;
        const monAccel = parseFloat(document.getElementById('monitor-accel-input').value) || 1.2;
        const magEnabled = document.getElementById('magnetism-enabled').checked;
        const magResistance = parseInt(document.getElementById('magnetism-resistance').value, 10) || 15;

        const pinEnabled = document.getElementById('security-pin-enabled').checked;
        const pinVal = (document.getElementById('security-pin-input').value || '1234').trim();

        const currentSettings = (this.info && this.info.settings) ? this.info.settings : {};
        const newSettings = {
            ...currentSettings,
            boundaryMagnetism: {
                enabled: magEnabled,
                resistance: magResistance,
                breakthroughVelocity: 25
            },
            security: {
                pinAuthEnabled: pinEnabled,
                pin: pinVal
            },
            perMonitorProfiles: {
                ...(currentSettings.perMonitorProfiles || {}),
                [this.selectedMonId]: {
                    ...(currentSettings.perMonitorProfiles && currentSettings.perMonitorProfiles[this.selectedMonId]),
                    dpi: monDpi,
                    acceleration: monAccel
                }
            }
        };

        try {
            const res = await fetch('/api/settings', {
                method: 'POST',
                headers: { 'Content-Type': 'application/json' },
                body: JSON.stringify(newSettings)
            });
            const data = await res.json();
            if (res.ok && data.success) {
                this.showToast(this.t('Ayarlar kaydedildi', 'Settings saved'));
                this.loadInfo();
            } else {
                const code = data.code ? ` (${data.code})` : '';
                this.showToast(this.t(`Kaydetme hatası${code}`, `Save failed${code}`), true);
            }
        } catch (e) {
            this.showToast(this.t('Ayarlar kaydedilirken hata oluştu', 'Error saving settings'), true);
        }
    }

    initTestCanvas() {
        const testArea = document.getElementById('live-test-area');
        const testCursor = document.getElementById('live-test-cursor');
        if (!testArea || !testCursor) return;

        testArea.addEventListener('mousemove', (e) => {
            const rect = testArea.getBoundingClientRect();
            const mouseX = e.clientX - rect.left;
            const mouseY = e.clientY - rect.top;
            testCursor.style.left = `${mouseX}px`;
            testCursor.style.top = `${mouseY}px`;
        });
    }
}

window.addEventListener('DOMContentLoaded', () => {
    window.admin = new AdminDashboard();
});
