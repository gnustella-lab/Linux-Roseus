//! Coleta de dados do sistema, separada da UI.
//!
//! Nada aqui conhece GTK: `Coletor` fala com o `sysinfo` e devolve um
//! `Snapshot` pronto para ser exibido. Os helpers de formatação e de delta são
//! funções livres, cobertas por testes que rodam sem display.

use std::time::Instant;

use sysinfo::{
    CpuRefreshKind, Disks, MemoryRefreshKind, Networks, Pid, ProcessRefreshKind,
    ProcessesToUpdate, RefreshKind, System,
};

/// Um processo como a lista mostra: já normalizado para a máquina inteira.
#[derive(Debug, Clone)]
pub struct ProcessoInfo {
    pub pid: u32,
    pub name: String,
    /// Percentual da máquina (0..100), não do núcleo.
    pub cpu: f32,
    pub mem_bytes: u64,
}

/// Um ponto de montagem com espaço total > 0.
#[derive(Debug, Clone)]
pub struct DiscoInfo {
    pub local: String,
    pub total: u64,
    pub usado: u64,
}

/// Uma leitura completa, sem referência a nada do `sysinfo`.
#[derive(Debug, Clone)]
pub struct Snapshot {
    pub cpu_global: f32,
    /// Uso de cada núcleo, 0..100.
    pub cpus: Vec<f32>,
    pub mem_total: u64,
    pub mem_used: u64,
    pub swap_total: u64,
    pub swap_used: u64,
    pub disks: Vec<DiscoInfo>,
    /// Bytes recebidos por segundo, somando todas as interfaces menos a `lo`.
    pub rx_bytes_s: f64,
    /// Bytes enviados por segundo, mesma soma.
    pub tx_bytes_s: f64,
    pub processos: Vec<ProcessoInfo>,
}

/// Guarda as fontes de dados entre amostras.
pub struct Coletor {
    sys: System,
    disks: Disks,
    networks: Networks,
    /// (bytes recebidos, bytes enviados, instante) da amostra anterior.
    prev: Option<(u64, u64, Instant)>,
}

impl Coletor {
    pub fn new() -> Self {
        // A amostra inicial já popula CPUs, memória e processos. Ela serve de
        // base para o primeiro delta: a leitura seguinte, um segundo depois,
        // produz uso de CPU e de processo válidos.
        let sys = System::new_with_specifics(
            RefreshKind::nothing()
                .with_cpu(CpuRefreshKind::everything())
                .with_memory(MemoryRefreshKind::everything())
                .with_processes(ProcessRefreshKind::nothing().with_cpu().with_memory()),
        );
        Self {
            sys,
            disks: Disks::new_with_refreshed_list(),
            networks: Networks::new_with_refreshed_list(),
            prev: None,
        }
    }

    /// Lê tudo uma vez. A primeira chamada devolve taxas de rede em 0.0.
    pub fn sample(&mut self) -> Snapshot {
        self.sys.refresh_cpu_all();
        self.sys.refresh_memory();
        self.sys.refresh_processes_specifics(
            ProcessesToUpdate::All,
            true,
            ProcessRefreshKind::nothing().with_cpu().with_memory(),
        );
        self.disks.refresh(true);
        self.networks.refresh(true);

        let nucleos = self.ncores();
        let cpus = self
            .sys
            .cpus()
            .iter()
            .map(|c| c.cpu_usage().clamp(0.0, 100.0))
            .collect();

        let (rx_total, tx_total) = somar_rede(&self.networks);
        let agora = Instant::now();
        let (rx_bytes_s, tx_bytes_s) = match self.prev {
            Some((rx_antes, tx_antes, instante)) => {
                let secs = agora.duration_since(instante).as_secs_f64();
                (taxa(rx_total, rx_antes, secs), taxa(tx_total, tx_antes, secs))
            }
            None => (0.0, 0.0),
        };
        self.prev = Some((rx_total, tx_total, agora));

        let mut processos: Vec<ProcessoInfo> = self
            .sys
            .processes()
            .iter()
            .map(|(pid, p)| ProcessoInfo {
                pid: pid.as_u32(),
                name: p.name().to_string_lossy().to_string(),
                cpu: cpu_normalizada(p.cpu_usage(), nucleos),
                mem_bytes: p.memory(),
            })
            .collect();
        // Maior CPU primeiro; empate vai para quem usa mais memória.
        processos.sort_by(|a, b| {
            b.cpu
                .partial_cmp(&a.cpu)
                .unwrap_or(std::cmp::Ordering::Equal)
                .then(b.mem_bytes.cmp(&a.mem_bytes))
        });

        let disks = self
            .disks
            .list()
            .iter()
            .filter(|d| d.total_space() > 0)
            .map(|d| DiscoInfo {
                local: d.mount_point().display().to_string(),
                total: d.total_space(),
                usado: d.total_space().saturating_sub(d.available_space()),
            })
            .collect();

        Snapshot {
            cpu_global: self.sys.global_cpu_usage().clamp(0.0, 100.0),
            cpus,
            mem_total: self.sys.total_memory(),
            mem_used: self.sys.used_memory(),
            swap_total: self.sys.total_swap(),
            swap_used: self.sys.used_swap(),
            disks,
            rx_bytes_s,
            tx_bytes_s,
            processos,
        }
    }

    /// Pede o encerramento do processo. Devolve falso se ele sumiu ou se a
    /// permissão foi negada.
    pub fn kill(&mut self, pid: u32) -> bool {
        // `Process::kill` manda SIGKILL; aqui queremos SIGTERM, que dá tempo
        // de o programa salvar o que estiver aberto.
        match self.sys.process(Pid::from_u32(pid)) {
            Some(p) => p
                .kill_with(sysinfo::Signal::Term)
                .unwrap_or_else(|| p.kill()),
            None => false,
        }
    }

    pub fn ncores(&self) -> usize {
        self.sys.cpus().len().max(1)
    }
}

/// Soma os contadores acumulados de todas as interfaces, menos loopback.
fn somar_rede(networks: &Networks) -> (u64, u64) {
    let mut rx = 0u64;
    let mut tx = 0u64;
    for (nome, dados) in networks.list() {
        if nome == "lo" {
            continue;
        }
        rx = rx.saturating_add(dados.total_received());
        tx = tx.saturating_add(dados.total_transmitted());
    }
    (rx, tx)
}

/// taxa = delta / segundos. Contador que diminuiu (interface recriada) ou
/// intervalo inválido resultam em 0.0.
pub fn taxa(depois: u64, antes: u64, secs: f64) -> f64 {
    if secs <= 0.0 || depois < antes {
        return 0.0;
    }
    (depois - antes) as f64 / secs
}

/// Converte o uso bruto de um processo (que o sysinfo mede em relação a um
/// núcleo, podendo passar de 100%) em fatia da máquina.
pub fn cpu_normalizada(bruto: f32, nucleos: usize) -> f32 {
    if nucleos == 0 {
        return 0.0;
    }
    (bruto / nucleos as f32).clamp(0.0, 100.0)
}

/// GiB com uma casa, como as pessoas leem memória.
pub fn gib(bytes: u64) -> String {
    format!("{:.1} GiB", bytes as f64 / 1024.0 / 1024.0 / 1024.0)
}

/// Taxa de rede legível: KiB/s inteiro abaixo de 1 MiB/s, senão MiB/s com
/// uma casa.
pub fn formata_taxa(bytes_por_seg: f64) -> String {
    let kib = if bytes_por_seg.is_finite() && bytes_por_seg > 0.0 {
        bytes_por_seg / 1024.0
    } else {
        0.0
    };
    if kib < 1024.0 {
        format!("{kib:.0} KiB/s")
    } else {
        format!("{:.1} MiB/s", kib / 1024.0)
    }
}

#[cfg(test)]
mod testes {
    use super::*;

    #[test]
    fn gib_de_um_gib() {
        assert_eq!(gib(1024 * 1024 * 1024), "1.0 GiB");
    }

    #[test]
    fn taxa_normal() {
        assert_eq!(taxa(2000, 1000, 2.0), 500.0);
    }

    #[test]
    fn taxa_com_contador_zerado() {
        assert_eq!(taxa(100, 1000, 1.0), 0.0);
    }

    #[test]
    fn taxa_com_tempo_zero() {
        assert_eq!(taxa(2000, 1000, 0.0), 0.0);
        assert_eq!(taxa(2000, 1000, -1.0), 0.0);
    }

    #[test]
    fn normalizacao_de_oito_nucleos() {
        // 800% brutos em 8 núcleos é a máquina inteira.
        assert_eq!(cpu_normalizada(800.0, 8), 100.0);
        assert_eq!(cpu_normalizada(400.0, 8), 50.0);
    }

    #[test]
    fn normalizacao_nao_passa_dos_limites() {
        assert_eq!(cpu_normalizada(-5.0, 4), 0.0);
        assert_eq!(cpu_normalizada(1000.0, 4), 100.0);
    }

    #[test]
    fn formata_taxa_em_kib_e_mib() {
        assert_eq!(formata_taxa(0.0), "0 KiB/s");
        assert_eq!(formata_taxa(812.0 * 1024.0), "812 KiB/s");
        assert_eq!(formata_taxa(1.5 * 1024.0 * 1024.0), "1.5 MiB/s");
    }
}