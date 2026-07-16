use crate::fault::FaultPolicy;
use crate::fault_http::FaultHttpClient;
use world_fs::MemoryDirectory;
use world_http::{HttpResponse, SimulatedHttpClient};
use world_random::{ChoiceStream, SeededRandom};
use world_time::VirtualClock;

/// Network behavior model for simulation.
#[derive(Debug, Clone)]
pub enum NetworkModel {
    Reliable,
    Unreliable(FaultPolicy),
}

impl NetworkModel {
    pub fn unreliable() -> Self {
        Self::Unreliable(FaultPolicy::unreliable())
    }
}

/// Disk/filesystem behavior model.
#[derive(Debug, Clone, Copy, Default)]
pub enum DiskModel {
    #[default]
    Memory,
    CrashConsistent,
}

/// Complete simulation environment.
pub struct Simulation {
    pub seed: u64,
    pub clock: VirtualClock,
    pub random: SeededRandom,
    pub choices: ChoiceStream,
    pub filesystem: MemoryDirectory,
    pub http: FaultHttpClient<SimulatedHttpClient>,
    pub network: NetworkModel,
    pub disk: DiskModel,
    pub faults: FaultPolicy,
}

pub struct SimulationBuilder {
    seed: u64,
    network: NetworkModel,
    disk: DiskModel,
    faults: FaultPolicy,
    http_stubs: Vec<(String, HttpResponse)>,
}

impl Simulation {
    pub fn builder(seed: u64) -> SimulationBuilder {
        SimulationBuilder {
            seed,
            network: NetworkModel::Reliable,
            disk: DiskModel::default(),
            faults: FaultPolicy::none(),
            http_stubs: Vec::new(),
        }
    }

    pub fn from_seed(seed: u64) -> Self {
        Self::builder(seed).build()
    }
}

impl SimulationBuilder {
    pub fn with_network(mut self, model: NetworkModel) -> Self {
        self.network = model;
        self
    }

    pub fn with_filesystem(mut self, disk: DiskModel) -> Self {
        self.disk = disk;
        self
    }

    pub fn with_fault_policy(mut self, faults: FaultPolicy) -> Self {
        self.faults = faults;
        self
    }

    pub fn stub_http(
        mut self,
        url: impl Into<String>,
        response: HttpResponse,
    ) -> Self {
        self.http_stubs.push((url.into(), response));
        self
    }

    pub fn build(self) -> Simulation {
        let random = SeededRandom::from_seed(self.seed);
        let choices = random.branch("sim");
        let clock = VirtualClock::new();
        let mut inner = SimulatedHttpClient::new();
        for (url, resp) in self.http_stubs {
            inner = inner.stub(url, resp);
        }
        let policy = match &self.network {
            NetworkModel::Reliable => FaultPolicy::none(),
            NetworkModel::Unreliable(p) => p.clone(),
        };
        let http = FaultHttpClient::new(inner, policy, choices.clone()).with_clock(clock.clone());
        Simulation {
            seed: self.seed,
            clock,
            random: random.clone(),
            choices,
            filesystem: MemoryDirectory::new(),
            http,
            network: self.network,
            disk: self.disk,
            faults: self.faults,
        }
    }
}
