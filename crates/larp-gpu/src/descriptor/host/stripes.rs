//! LARP_DESCRIPTOR_STRIPES selects the mapping once per heap. The default keeps the
//! original 64 low-bit locks. Modes 1 and 2 hash the slot into at most 1024 and
//! 16384 cache-line-sized locks respectively (64 KiB and 1 MiB per large heap).

// Adapted from Darner 710852a (descriptor/host.rs), based on ReVIctory
// 74ff043. The mapping is fixed for each heap's entire lifetime. Every
// reader, writer, eviction check and try-lock must choose the same stripe.
pub(super) struct Stripes {
    bits: u32,
    hash: bool,
}
impl Stripes {
    pub(super) fn new(count: usize, mode: u8) -> Self {
        let cap = match mode {
            1 => 10,
            2 => 14,
            _ => 6,
        };
        let bits = count
            .min(1 << cap)
            .next_power_of_two()
            .trailing_zeros()
            .clamp(6, cap);
        Self {
            bits,
            hash: cap != 6,
        }
    }
    pub(super) fn len(&self) -> usize {
        1usize << self.bits
    }
    #[inline]
    pub(super) fn at(&self, index: u32) -> usize {
        if self.hash {
            (index.wrapping_mul(0x9e37_79b1) >> (32 - self.bits)) as usize
        } else {
            index as usize & 63
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn descriptor_stripes_are_bounded_and_spread_regular_strides() {
        for size in [0, 1, 63, 128, 4096, 1000000, u32::MAX as usize] {
            for mode in [0, 1, 2] {
                let map = Stripes::new(size, mode);
                assert!((64..=16384).contains(&map.len()));
                for i in 0..10000 {
                    assert!(map.at(i) < map.len());
                }
                if mode == 0 {
                    assert_eq!(map.at(128), 0);
                }
            }
        }
        let m = Stripes::new(1 << 20, 2);
        assert!(
            (0..256)
                .map(|i| m.at(i * 64))
                .collect::<std::collections::HashSet<_>>()
                .len()
                > 200
        );
    }

    /// Measures actual CPU-side D3D12 descriptor writes through the same
    /// lock mapping and aligned lock type as HostHeap. No GPU dispatch.
    #[test]
    #[ignore = "hardware benchmark: native D3D12 descriptor writes"]
    fn benchmark_native_descriptor_writes() {
        use super::super::{MadeStripe, null_view_desc};
        use std::sync::{Barrier, Mutex};
        use std::time::Instant;
        use windows::Win32::Graphics::Direct3D::D3D_FEATURE_LEVEL_12_0;
        use windows::Win32::Graphics::Direct3D12::*;
        use windows::Win32::Graphics::Dxgi::{
            CreateDXGIFactory2, DXGI_ADAPTER_FLAG_SOFTWARE, DXGI_CREATE_FACTORY_FLAGS,
            IDXGIAdapter1, IDXGIFactory4,
        };

        const THREADS: usize = 8;
        const ITERATIONS: usize = 16_384;
        const PER_THREAD: usize = 65_536;
        const COUNT: usize = THREADS * PER_THREAD;

        // SAFETY: local device/adapter queries; the heap and device remain live
        // through every scoped worker below.
        let (device, heap, cpu, step) = unsafe {
            let mut device: Option<ID3D12Device> = None;
            D3D12CreateDevice(None, D3D_FEATURE_LEVEL_12_0, &mut device).unwrap();
            let device = device.unwrap();
            let factory: IDXGIFactory4 =
                CreateDXGIFactory2(DXGI_CREATE_FACTORY_FLAGS(0)).unwrap();
            let adapter: IDXGIAdapter1 =
                factory.EnumAdapterByLuid(device.GetAdapterLuid()).unwrap();
            let desc = adapter.GetDesc1().unwrap();
            assert_eq!(desc.Flags & DXGI_ADAPTER_FLAG_SOFTWARE.0 as u32, 0);
            eprintln!(
                "D3D12 adapter: {}",
                String::from_utf16_lossy(&desc.Description).trim_end_matches('\0')
            );
            let heap: ID3D12DescriptorHeap = device
                .CreateDescriptorHeap(&D3D12_DESCRIPTOR_HEAP_DESC {
                    Type: D3D12_DESCRIPTOR_HEAP_TYPE_CBV_SRV_UAV,
                    NumDescriptors: COUNT as u32,
                    ..Default::default()
                })
                .unwrap();
            let cpu = heap.GetCPUDescriptorHandleForHeapStart().ptr;
            let step = device.GetDescriptorHandleIncrementSize(
                D3D12_DESCRIPTOR_HEAP_TYPE_CBV_SRV_UAV,
            ) as usize;
            (device, heap, cpu, step)
        };

        eprintln!("round,pattern,mode,elapsed_ms,contended,ops");
        // Round 0 warms the driver. Rotate order to reduce ordering bias.
        for round in 0..7 {
            for p in 0..2 {
                let pattern = (p + round) % 2;
                for m in 0..3 {
                    let mode = ((m + round) % 3) as u8;
                    let mapping = Stripes::new(COUNT, mode);
                    let locks: Vec<_> = (0..mapping.len())
                        .map(|_| MadeStripe(Mutex::new(())))
                        .collect();
                    let ready = Barrier::new(THREADS + 1);
                    let (elapsed, contended) = std::thread::scope(|scope| {
                        let mut workers = Vec::with_capacity(THREADS);
                        for t in 0..THREADS {
                            let (device, mapping, locks, ready) =
                                (&device, &mapping, &locks, &ready);
                            workers.push(scope.spawn(move || {
                                let desc = null_view_desc();
                                let mut contended = 0u64;
                                ready.wait();
                                for i in 0..ITERATIONS {
                                    let stride = if pattern == 0 { 1 } else { 64 };
                                    let slot = t * PER_THREAD + (i & 1023) * stride;
                                    let lock = &locks[mapping.at(slot as u32)].0;
                                    let _guard = match lock.try_lock() {
                                        Ok(guard) => guard,
                                        Err(_) => {
                                            contended += 1;
                                            lock.lock().unwrap()
                                        }
                                    };
                                    let handle = D3D12_CPU_DESCRIPTOR_HANDLE {
                                        ptr: cpu + slot * step,
                                    };
                                    // SAFETY: the CPU-only heap is live, slot is in bounds
                                    // and each thread owns a disjoint range. The null SRV
                                    // description is valid; the lock models HostHeap.
                                    unsafe {
                                        device.CreateShaderResourceView(
                                            None::<&ID3D12Resource>,
                                            Some(&desc),
                                            handle,
                                        );
                                    }
                                }
                                contended
                            }));
                        }
                        let start = Instant::now();
                        ready.wait();
                        let count: u64 =
                            workers.into_iter().map(|w| w.join().unwrap()).sum();
                        (start.elapsed(), count)
                    });
                    // SAFETY: all workers have completed, device still live.
                    unsafe { device.GetDeviceRemovedReason() }.unwrap();
                    if round != 0 {
                        eprintln!(
                            "{round},{pattern},{mode},{:.6},{contended},{}",
                            elapsed.as_secs_f64() * 1000.0,
                            THREADS * ITERATIONS
                        );
                    }
                }
            }
        }
        drop(heap);
    }

    #[test]
    fn default_and_unknown_modes_keep_the_original_mapping() {
        for mode in [0, 3, 255] {
            let m = Stripes::new(1_000_000, mode);
            assert_eq!(m.len(), 64);
            for i in [0, 1, 63, 64, 999_999, u32::MAX] {
                assert_eq!(m.at(i), i as usize & 63);
            }
        }
        assert_eq!(Stripes::new(1_000_000, 1).len(), 1024);
        assert_eq!(Stripes::new(1_000_000, 2).len(), 16384);
    }
}
