// Crews page — multi-agent team orchestration + shared scratchpad
function crewsPage() {
  return {
    crews: [],
    loading: true,
    loadError: '',
    agents: [],
    // Create modal
    showCreate: false,
    newCrew: { name: '', description: '', members: [{ agent_id: '', role: 'leader' }] },
    // Run task modal
    runModal: null,
    runInput: '',
    runResult: null,
    running: false,
    // Tasks modal
    tasksModal: null,
    tasks: [],
    // Scratchpad modal
    padModal: null,
    padEntries: [],
    padNewKey: '',
    padNewValue: '',
    padAgentId: '',

    async loadCrews() {
      this.loading = true;
      this.loadError = '';
      try {
        var results = await Promise.allSettled([
          OpenFangAPI.get('/api/crews'),
          OpenFangAPI.get('/api/agents'),
        ]);
        if (results[0].status === 'fulfilled') this.crews = results[0].value || [];
        if (results[1].status === 'fulfilled') this.agents = results[1].value || [];
      } catch (e) {
        this.loadError = e.message || 'Failed to load crews';
      }
      this.loading = false;
    },

    loadData() { return this.loadCrews(); },

    agentName(agentId) {
      var a = this.agents.find(function(ag) { return ag.id === agentId; });
      return a ? a.name : agentId.slice(0, 8) + '...';
    },

    addMemberRow() {
      this.newCrew.members.push({ agent_id: '', role: 'worker' });
    },

    removeMemberRow(idx) {
      this.newCrew.members.splice(idx, 1);
    },

    async createCrew() {
      var members = this.newCrew.members.filter(function(m) { return m.agent_id; });
      if (!this.newCrew.name || members.length === 0) {
        alert('Name and at least one member required');
        return;
      }
      try {
        await OpenFangAPI.post('/api/crews', {
          name: this.newCrew.name,
          description: this.newCrew.description,
          members: members,
        });
        this.showCreate = false;
        this.newCrew = { name: '', description: '', members: [{ agent_id: '', role: 'leader' }] };
        this.loadCrews();
      } catch (e) {
        alert('Create failed: ' + (e.message || e));
      }
    },

    async deleteCrew(id) {
      if (!confirm('Delete this crew?')) return;
      try {
        await OpenFangAPI.delete('/api/crews/' + id);
        this.loadCrews();
      } catch (e) {
        alert('Delete failed: ' + (e.message || e));
      }
    },

    openRunModal(crew) {
      this.runModal = crew;
      this.runInput = '';
      this.runResult = null;
      this.running = false;
    },

    async executeTask() {
      if (!this.runInput.trim()) return;
      this.running = true;
      this.runResult = null;
      try {
        this.runResult = await OpenFangAPI.post('/api/crews/' + this.runModal.id + '/task', {
          input: this.runInput,
        });
      } catch (e) {
        this.runResult = { error: e.message || 'Task execution failed' };
      }
      this.running = false;
    },

    async viewTasks(crew) {
      this.tasksModal = crew;
      try {
        this.tasks = await OpenFangAPI.get('/api/crews/' + crew.id + '/tasks');
      } catch (e) {
        this.tasks = [];
      }
    },

    async openScratchpad(crew) {
      this.padModal = crew;
      this.padNewKey = '';
      this.padNewValue = '';
      this.padAgentId = crew.members.length ? crew.members[0].agent_id : '';
      try {
        this.padEntries = await OpenFangAPI.get('/api/crews/' + crew.id + '/scratchpad');
      } catch (e) {
        this.padEntries = [];
      }
    },

    async writePadEntry() {
      if (!this.padNewKey || !this.padAgentId) return;
      var val;
      try {
        val = JSON.parse(this.padNewValue);
      } catch (e) {
        val = this.padNewValue;
      }
      try {
        await OpenFangAPI.put('/api/crews/' + this.padModal.id + '/scratchpad/' + encodeURIComponent(this.padNewKey), {
          value: val,
          agent_id: this.padAgentId,
        });
        this.padNewKey = '';
        this.padNewValue = '';
        this.padEntries = await OpenFangAPI.get('/api/crews/' + this.padModal.id + '/scratchpad');
      } catch (e) {
        alert('Write failed: ' + (e.message || e));
      }
    },

    async deletePadEntry(key) {
      try {
        await OpenFangAPI.delete('/api/crews/' + this.padModal.id + '/scratchpad/' + encodeURIComponent(key));
        this.padEntries = await OpenFangAPI.get('/api/crews/' + this.padModal.id + '/scratchpad');
      } catch (e) {
        alert('Delete failed: ' + (e.message || e));
      }
    },

    async clearPad() {
      if (!confirm('Clear all scratchpad entries?')) return;
      try {
        await OpenFangAPI.delete('/api/crews/' + this.padModal.id + '/scratchpad');
        this.padEntries = [];
      } catch (e) {
        alert('Clear failed: ' + (e.message || e));
      }
    },

    stateColor(state) {
      if (state === 'completed') return 'var(--green)';
      if (state === 'failed') return 'var(--red)';
      if (state === 'running' || state === 'delegating' || state === 'reviewing' || state === 'synthesizing') return 'var(--accent)';
      return 'var(--text-dim)';
    },

    roleColor(role) {
      if (role === 'leader') return 'var(--accent)';
      if (role === 'reviewer') return 'var(--yellow, #e6a700)';
      if (role === 'synthesizer') return 'var(--green)';
      return 'var(--text-dim)';
    }
  };
}
