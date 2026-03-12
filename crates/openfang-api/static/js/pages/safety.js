// Safety & Operations page — ZeroClaw features dashboard
function safetyPage() {
  return {
    loading: true,
    estop: {},
    health: {},
    router: {},
    rag: {},
    tunnel: {},
    secretStore: {},
    skillforge: {},
    codeGraph: {},
    sops: {},
    scrubberInput: '',
    scrubberResult: null,

    async loadAll() {
      this.loading = true;
      try {
        var results = await Promise.allSettled([
          OpenFangAPI.get('/api/estop'),
          OpenFangAPI.get('/api/health-registry'),
          OpenFangAPI.get('/api/model-router'),
          OpenFangAPI.get('/api/rag'),
          OpenFangAPI.get('/api/tunnel/status'),
          OpenFangAPI.get('/api/secret-store/status'),
          OpenFangAPI.get('/api/skillforge/status'),
          OpenFangAPI.get('/api/code-graph/stats'),
          OpenFangAPI.get('/api/sop'),
        ]);
        if (results[0].status === 'fulfilled') this.estop = results[0].value;
        if (results[1].status === 'fulfilled') this.health = results[1].value;
        if (results[2].status === 'fulfilled') this.router = results[2].value;
        if (results[3].status === 'fulfilled') this.rag = results[3].value;
        if (results[4].status === 'fulfilled') this.tunnel = results[4].value;
        if (results[5].status === 'fulfilled') this.secretStore = results[5].value;
        if (results[6].status === 'fulfilled') this.skillforge = results[6].value;
        if (results[7].status === 'fulfilled') this.codeGraph = results[7].value;
        if (results[8].status === 'fulfilled') this.sops = results[8].value;
      } catch (e) {
        console.error('Safety page load error:', e);
      }
      this.loading = false;
    },

    async engageEstop(level) {
      if (!confirm('Are you sure you want to engage E-Stop level: ' + level + '?')) return;
      try {
        var res = await OpenFangAPI.post('/api/estop/engage', { level: level });
        if (res.ok) {
          this.estop = res.status || {};
          this.estop.is_engaged = true;
        }
        this.loadAll();
      } catch (e) {
        alert('E-Stop engage failed: ' + (e.message || e));
      }
    },

    async resumeEstop(level) {
      try {
        var res = await OpenFangAPI.post('/api/estop/resume', { level: level });
        if (res.ok) {
          this.estop = res.status || {};
        }
        this.loadAll();
      } catch (e) {
        alert('E-Stop resume failed: ' + (e.message || e));
      }
    },

    async testScrubber() {
      if (!this.scrubberInput) return;
      try {
        this.scrubberResult = await OpenFangAPI.post('/api/credential-scrubber/test', { text: this.scrubberInput });
      } catch (e) {
        this.scrubberResult = { scrubbed_text: 'Error: ' + (e.message || e), total_redactions: 0, types_found: [] };
      }
    }
  };
}
