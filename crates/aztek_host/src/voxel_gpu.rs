//! Experimental, headless Vulkan breadth-first traversal. The CPU supplies occupied cells and seeds.
use ash::{vk, Device, Entry, Instance};
use aztek_geo::voxel_bind::DistanceSolve;
use std::ffi::CStr;
use std::io::Cursor;

type Result<T> = std::result::Result<T, Box<dyn std::error::Error>>;

// ponytail: Bound frontier memory and dispatch length. A bind that exceeds either budget continues on CPU.
const FRONTIER_MAX: u32 = 16_777_216;
const MAX_DEPTH: u32 = 8192;
const BATCH: u32 = 64;

pub(crate) fn accelerate(
    dims: [u32; 3],
    occupancy: &[u32],
    targets: &[u32],
) -> std::result::Result<DistanceSolve, String> {
    let mut solver = Solver::new(dims, occupancy, targets).map_err(|e| e.to_string())?;
    Ok(Box::new(move |seeds| {
        solver.solve(seeds).map_err(|e| e.to_string())
    }))
}

struct VulkanInstance {
    _entry: Entry,
    raw: Instance,
}

impl Drop for VulkanInstance {
    fn drop(&mut self) {
        unsafe { self.raw.destroy_instance(None) }
    }
}

struct Context {
    _instance: VulkanInstance,
    device: Device,
    queue: vk::Queue,
    memory: vk::PhysicalDeviceMemoryProperties,
    pool: vk::CommandPool,
    cmd: vk::CommandBuffer,
    fence: vk::Fence,
}

impl Drop for Context {
    fn drop(&mut self) {
        unsafe {
            let _ = self.device.device_wait_idle();
            self.device.destroy_fence(self.fence, None);
            self.device.destroy_command_pool(self.pool, None);
            self.device.destroy_device(None);
        }
    }
}

impl Context {
    fn new(storage_bytes: u64) -> Result<Self> {
        unsafe {
            let entry = crate::gpu::load_vulkan()?;
            let app = vk::ApplicationInfo::default()
                .api_version(vk::API_VERSION_1_1)
                .application_name(c"Aztek bind");
            let raw = entry.create_instance(
                &vk::InstanceCreateInfo::default().application_info(&app),
                None,
            )?;
            let instance_owner = VulkanInstance { _entry: entry, raw };
            let instance = &instance_owner.raw;
            let mut candidates = Vec::new();
            for pd in instance.enumerate_physical_devices()? {
                let mut subgroup = vk::PhysicalDeviceSubgroupProperties::default();
                let mut ext = vk::PhysicalDeviceProperties2::default().push_next(&mut subgroup);
                instance.get_physical_device_properties2(pd, &mut ext);
                let props = ext.properties;
                if props.api_version < vk::API_VERSION_1_1
                    || props.device_type == vk::PhysicalDeviceType::CPU
                    || !subgroup
                        .supported_stages
                        .contains(vk::ShaderStageFlags::COMPUTE)
                    || !subgroup.supported_operations.contains(
                        vk::SubgroupFeatureFlags::ARITHMETIC | vk::SubgroupFeatureFlags::BALLOT,
                    )
                    || props.limits.max_compute_work_group_count[0] < 32768
                    || props.limits.max_per_stage_descriptor_storage_buffers < 7
                    || props.limits.max_descriptor_set_storage_buffers < 7
                    || u64::from(props.limits.max_storage_buffer_range) < storage_bytes
                {
                    continue;
                }
                for (index, family) in instance
                    .get_physical_device_queue_family_properties(pd)
                    .into_iter()
                    .enumerate()
                {
                    if family.queue_flags.contains(vk::QueueFlags::COMPUTE) {
                        let score =
                            u32::from(props.device_type == vk::PhysicalDeviceType::DISCRETE_GPU)
                                * 2
                                + u32::from(!family.queue_flags.contains(vk::QueueFlags::GRAPHICS));
                        candidates.push((score, pd, index as u32, props));
                    }
                }
            }
            let (_, pd, family, props) = candidates
                .into_iter()
                .max_by_key(|a| a.0)
                .ok_or("no Vulkan compute device")?;
            let priorities = [1.0];
            let q = [vk::DeviceQueueCreateInfo::default()
                .queue_family_index(family)
                .queue_priorities(&priorities)];
            let device = instance.create_device(
                pd,
                &vk::DeviceCreateInfo::default().queue_create_infos(&q),
                None,
            )?;
            let memory = instance.get_physical_device_memory_properties(pd);
            let queue = device.get_device_queue(family, 0);
            let mut context = Self {
                _instance: instance_owner,
                device,
                queue,
                memory,
                pool: vk::CommandPool::null(),
                cmd: vk::CommandBuffer::null(),
                fence: vk::Fence::null(),
            };
            let device = &context.device;
            context.pool = device.create_command_pool(
                &vk::CommandPoolCreateInfo::default()
                    .queue_family_index(family)
                    .flags(vk::CommandPoolCreateFlags::RESET_COMMAND_BUFFER),
                None,
            )?;
            context.cmd = device.allocate_command_buffers(
                &vk::CommandBufferAllocateInfo::default()
                    .command_pool(context.pool)
                    .command_buffer_count(1),
            )?[0];
            context.fence = device.create_fence(&vk::FenceCreateInfo::default(), None)?;
            log::debug!(
                "geomBind: Vulkan device {}",
                CStr::from_ptr(props.device_name.as_ptr()).to_string_lossy()
            );
            Ok(context)
        }
    }

    fn submit(&self, write: impl FnOnce(vk::CommandBuffer)) -> Result<()> {
        let d = &self.device;
        unsafe {
            d.reset_command_buffer(self.cmd, vk::CommandBufferResetFlags::empty())?;
            d.begin_command_buffer(
                self.cmd,
                &vk::CommandBufferBeginInfo::default()
                    .flags(vk::CommandBufferUsageFlags::ONE_TIME_SUBMIT),
            )?;
            write(self.cmd);
            d.end_command_buffer(self.cmd)?;
            d.reset_fences(&[self.fence])?;
            let commands = [self.cmd];
            d.queue_submit(
                self.queue,
                &[vk::SubmitInfo::default().command_buffers(&commands)],
                self.fence,
            )?;
            d.wait_for_fences(&[self.fence], true, u64::MAX)?;
        }
        Ok(())
    }
}

struct Buffer {
    device: Device,
    handle: vk::Buffer,
    memory: vk::DeviceMemory,
    size: u64,
}
impl Drop for Buffer {
    fn drop(&mut self) {
        unsafe {
            self.device.destroy_buffer(self.handle, None);
            self.device.free_memory(self.memory, None);
        }
    }
}
impl Buffer {
    fn new(ctx: &Context, words: usize, usage: vk::BufferUsageFlags, host: bool) -> Result<Self> {
        let d = &ctx.device;
        let size = words as u64 * 4;
        unsafe {
            let mut buffer = Self {
                device: d.clone(),
                handle: vk::Buffer::null(),
                memory: vk::DeviceMemory::null(),
                size,
            };
            buffer.handle = d.create_buffer(
                &vk::BufferCreateInfo::default()
                    .size(size)
                    .usage(usage)
                    .sharing_mode(vk::SharingMode::EXCLUSIVE),
                None,
            )?;
            let req = d.get_buffer_memory_requirements(buffer.handle);
            let flags = if host {
                vk::MemoryPropertyFlags::HOST_VISIBLE | vk::MemoryPropertyFlags::HOST_COHERENT
            } else {
                vk::MemoryPropertyFlags::DEVICE_LOCAL
            };
            let index = (0..ctx.memory.memory_type_count)
                .filter(|i| {
                    req.memory_type_bits & (1 << i) != 0
                        && ctx.memory.memory_types[*i as usize]
                            .property_flags
                            .contains(flags)
                })
                .max_by_key(|&i| {
                    u32::from(ctx.memory.memory_types[i as usize].property_flags.contains(
                        if host {
                            vk::MemoryPropertyFlags::HOST_CACHED
                        } else {
                            vk::MemoryPropertyFlags::DEVICE_LOCAL
                        },
                    ))
                })
                .ok_or("no compatible Vulkan memory type")?;
            buffer.memory = d.allocate_memory(
                &vk::MemoryAllocateInfo::default()
                    .allocation_size(req.size)
                    .memory_type_index(index),
                None,
            )?;
            d.bind_buffer_memory(buffer.handle, buffer.memory, 0)?;
            Ok(buffer)
        }
    }

    fn write(&self, values: &[u32]) -> Result<()> {
        assert!(values.len() as u64 * 4 <= self.size);
        unsafe {
            let p =
                self.device
                    .map_memory(self.memory, 0, self.size, vk::MemoryMapFlags::empty())?;
            p.cast::<u32>()
                .copy_from_nonoverlapping(values.as_ptr(), values.len());
            self.device.unmap_memory(self.memory);
        }
        Ok(())
    }

    fn read(&self) -> Result<Vec<u32>> {
        unsafe {
            let p =
                self.device
                    .map_memory(self.memory, 0, self.size, vk::MemoryMapFlags::empty())?;
            let data = std::slice::from_raw_parts(p.cast::<u32>(), self.size as usize / 4).to_vec();
            self.device.unmap_memory(self.memory);
            Ok(data)
        }
    }

    fn info(&self) -> vk::DescriptorBufferInfo {
        vk::DescriptorBufferInfo::default()
            .buffer(self.handle)
            .offset(0)
            .range(self.size)
    }
}

struct Solver {
    occupancy: Buffer,
    visited: Buffer,
    frontier: [Buffer; 2],
    state: Buffer,
    targets: Buffer,
    result: Buffer,
    layout: vk::DescriptorSetLayout,
    pipeline_layout: vk::PipelineLayout,
    pipeline: vk::Pipeline,
    descriptor_pool: vk::DescriptorPool,
    sets: [vk::DescriptorSet; 2],
    dims: [u32; 3],
    capacity: u32,
    count: u32,
    filter_mask: u32,
    ctx: Context,
}

impl Drop for Solver {
    fn drop(&mut self) {
        let d = &self.ctx.device;
        unsafe {
            let _ = d.device_wait_idle();
            d.destroy_descriptor_pool(self.descriptor_pool, None);
            d.destroy_pipeline(self.pipeline, None);
            d.destroy_pipeline_layout(self.pipeline_layout, None);
            d.destroy_descriptor_set_layout(self.layout, None);
        }
    }
}

impl Solver {
    fn new(dims: [u32; 3], occupancy: &[u32], targets: &[u32]) -> Result<Self> {
        let cells = dims
            .iter()
            .try_fold(1u32, |total, &axis| total.checked_mul(axis))
            .filter(|&cells| cells > 0)
            .ok_or("invalid Vulkan grid size")?;
        if occupancy.len() as u64 != u64::from(cells).div_ceil(32)
            || targets.last().is_some_and(|&last| last >= cells)
        {
            return Err("invalid Vulkan occupancy or target list".into());
        }
        let capacity = cells.min(FRONTIER_MAX);
        let storage = vk::BufferUsageFlags::STORAGE_BUFFER | vk::BufferUsageFlags::TRANSFER_DST;
        let bits = (targets.len().saturating_mul(16))
            .clamp(8192, 1 << 24)
            .next_power_of_two();
        let mut named = targets.to_vec();
        named.resize(targets.len() + bits / 32, 0);
        for &voxel in targets {
            let bucket =
                ((voxel ^ (voxel >> 16)).wrapping_mul(0x9e3779b9) & (bits as u32 - 1)) as usize;
            named[targets.len() + bucket / 32] |= 1 << (bucket % 32);
        }
        let buffer_size = [occupancy.len(), capacity as usize, named.len()]
            .into_iter()
            .max()
            .unwrap() as u64
            * 4;
        let ctx = Context::new(buffer_size)?;
        let d = &ctx.device;
        let occ = Buffer::new(&ctx, occupancy.len(), storage, false)?;
        let visited = Buffer::new(&ctx, occupancy.len(), storage, false)?;
        let frontier = [
            Buffer::new(&ctx, capacity as usize, storage, false)?,
            Buffer::new(&ctx, capacity as usize, storage, false)?,
        ];
        let state = Buffer::new(
            &ctx,
            7,
            storage | vk::BufferUsageFlags::INDIRECT_BUFFER,
            true,
        )?;
        let target_buffer = Buffer::new(&ctx, named.len(), storage, false)?;
        let result = Buffer::new(&ctx, targets.len().max(1), storage, true)?;
        let staging = Buffer::new(
            &ctx,
            occupancy.len() + named.len(),
            vk::BufferUsageFlags::TRANSFER_SRC,
            true,
        )?;
        unsafe {
            let p = d
                .map_memory(staging.memory, 0, staging.size, vk::MemoryMapFlags::empty())?
                .cast::<u32>();
            p.copy_from_nonoverlapping(occupancy.as_ptr(), occupancy.len());
            p.add(occupancy.len())
                .copy_from_nonoverlapping(named.as_ptr(), named.len());
            d.unmap_memory(staging.memory);
        }
        ctx.submit(|cmd| unsafe {
            d.cmd_copy_buffer(
                cmd,
                staging.handle,
                occ.handle,
                &[vk::BufferCopy::default().size(occ.size)],
            );
            d.cmd_copy_buffer(
                cmd,
                staging.handle,
                target_buffer.handle,
                &[vk::BufferCopy::default()
                    .src_offset(occ.size)
                    .size(target_buffer.size)],
            );
        })?;
        // Own partially created resources so setup failures can fall back without leaking device objects.
        let mut solver = Self {
            occupancy: occ,
            visited,
            frontier,
            state,
            targets: target_buffer,
            result,
            layout: vk::DescriptorSetLayout::null(),
            pipeline_layout: vk::PipelineLayout::null(),
            pipeline: vk::Pipeline::null(),
            descriptor_pool: vk::DescriptorPool::null(),
            sets: [vk::DescriptorSet::null(); 2],
            dims,
            capacity,
            count: targets.len() as u32,
            filter_mask: bits as u32 - 1,
            ctx,
        };
        solver.setup_pipeline()?;
        Ok(solver)
    }

    fn setup_pipeline(&mut self) -> Result<()> {
        let d = &self.ctx.device;
        unsafe {
            let bindings: Vec<_> = (0..7)
                .map(|index| {
                    vk::DescriptorSetLayoutBinding::default()
                        .binding(index)
                        .descriptor_type(vk::DescriptorType::STORAGE_BUFFER)
                        .descriptor_count(1)
                        .stage_flags(vk::ShaderStageFlags::COMPUTE)
                })
                .collect();
            self.layout = d.create_descriptor_set_layout(
                &vk::DescriptorSetLayoutCreateInfo::default().bindings(&bindings),
                None,
            )?;
            let layouts = [self.layout, self.layout];
            let push = [vk::PushConstantRange::default()
                .stage_flags(vk::ShaderStageFlags::COMPUTE)
                .size(36)];
            self.pipeline_layout = d.create_pipeline_layout(
                &vk::PipelineLayoutCreateInfo::default()
                    .set_layouts(&layouts[..1])
                    .push_constant_ranges(&push),
                None,
            )?;
            let code = include_bytes!("../assets/shaders/geodesic.spv");
            let spirv = ash::util::read_spv(&mut Cursor::new(code))?;
            let shader =
                d.create_shader_module(&vk::ShaderModuleCreateInfo::default().code(&spirv), None)?;
            let stage = vk::PipelineShaderStageCreateInfo::default()
                .stage(vk::ShaderStageFlags::COMPUTE)
                .module(shader)
                .name(c"main");
            let pipeline_result = d.create_compute_pipelines(
                vk::PipelineCache::null(),
                &[vk::ComputePipelineCreateInfo::default()
                    .layout(self.pipeline_layout)
                    .stage(stage)],
                None,
            );
            d.destroy_shader_module(shader, None);
            self.pipeline = match pipeline_result {
                Ok(pipelines) => pipelines[0],
                Err((pipelines, e)) => {
                    for pipeline in pipelines {
                        d.destroy_pipeline(pipeline, None);
                    }
                    return Err(e.into());
                }
            };
            let sizes = [vk::DescriptorPoolSize::default()
                .ty(vk::DescriptorType::STORAGE_BUFFER)
                .descriptor_count(14)];
            self.descriptor_pool = d.create_descriptor_pool(
                &vk::DescriptorPoolCreateInfo::default()
                    .max_sets(2)
                    .pool_sizes(&sizes),
                None,
            )?;
            let sets = d.allocate_descriptor_sets(
                &vk::DescriptorSetAllocateInfo::default()
                    .descriptor_pool(self.descriptor_pool)
                    .set_layouts(&layouts),
            )?;
            self.sets.copy_from_slice(&sets);
            for i in 0..2 {
                let info = [
                    self.occupancy.info(),
                    self.visited.info(),
                    self.frontier[i].info(),
                    self.frontier[i ^ 1].info(),
                    self.state.info(),
                    self.targets.info(),
                    self.result.info(),
                ];
                let writes: Vec<_> = info
                    .iter()
                    .enumerate()
                    .map(|(binding, desc)| {
                        vk::WriteDescriptorSet::default()
                            .dst_set(self.sets[i])
                            .dst_binding(binding as u32)
                            .descriptor_type(vk::DescriptorType::STORAGE_BUFFER)
                            .buffer_info(std::slice::from_ref(desc))
                    })
                    .collect();
                d.update_descriptor_sets(&writes, &[]);
            }
        }
        Ok(())
    }

    fn solve(&mut self, seeds: &[u32]) -> Result<Vec<u32>> {
        let d = &self.ctx.device;
        if seeds.is_empty() || self.count == 0 {
            return Ok(vec![u32::MAX; self.count as usize]);
        }
        if seeds.len() > 16384 || seeds.len() > self.capacity as usize {
            return Err("too many initial voxels".into());
        }
        let mut bits = std::collections::BTreeMap::new();
        for &i in seeds {
            *bits.entry(i / 32).or_insert(0u32) |= 1 << (i % 32);
        }
        self.state.write(&[seeds.len() as u32, 0, 0, 0, 0, 0, 0])?;
        self.ctx.submit(|cmd| unsafe {
            d.cmd_fill_buffer(cmd, self.visited.handle, 0, self.visited.size, 0);
            d.cmd_fill_buffer(cmd, self.result.handle, 0, self.result.size, u32::MAX);
            let mem = [vk::MemoryBarrier::default()
                .src_access_mask(vk::AccessFlags::TRANSFER_WRITE)
                .dst_access_mask(vk::AccessFlags::TRANSFER_WRITE)];
            d.cmd_pipeline_barrier(
                cmd,
                vk::PipelineStageFlags::TRANSFER,
                vk::PipelineStageFlags::TRANSFER,
                vk::DependencyFlags::empty(),
                &mem,
                &[],
                &[],
            );
            for (word, mask) in bits {
                d.cmd_update_buffer(
                    cmd,
                    self.visited.handle,
                    u64::from(word) * 4,
                    bytemuck::cast_slice(&[mask]),
                );
            }
            d.cmd_update_buffer(cmd, self.frontier[0].handle, 0, bytemuck::cast_slice(seeds));
        })?;
        let [nx, ny, nz] = self.dims;
        for block in (0..MAX_DEPTH).step_by(BATCH as usize) {
            self.ctx.submit(|cmd| unsafe {
                let stages =
                    vk::PipelineStageFlags::COMPUTE_SHADER | vk::PipelineStageFlags::DRAW_INDIRECT;
                let mem = [vk::MemoryBarrier::default()
                    .src_access_mask(
                        vk::AccessFlags::SHADER_WRITE | vk::AccessFlags::TRANSFER_WRITE,
                    )
                    .dst_access_mask(
                        vk::AccessFlags::SHADER_READ
                            | vk::AccessFlags::SHADER_WRITE
                            | vk::AccessFlags::INDIRECT_COMMAND_READ,
                    )];
                let barrier = || {
                    d.cmd_pipeline_barrier(
                        cmd,
                        stages | vk::PipelineStageFlags::TRANSFER,
                        stages,
                        vk::DependencyFlags::empty(),
                        &mem,
                        &[],
                        &[],
                    )
                };
                barrier();
                d.cmd_bind_pipeline(cmd, vk::PipelineBindPoint::COMPUTE, self.pipeline);
                for depth in block..block + BATCH {
                    let parity = depth & 1;
                    d.cmd_bind_descriptor_sets(
                        cmd,
                        vk::PipelineBindPoint::COMPUTE,
                        self.pipeline_layout,
                        0,
                        &[self.sets[parity as usize]],
                        &[],
                    );
                    let mut pc = [
                        nx,
                        ny,
                        nz,
                        self.capacity,
                        self.count,
                        parity,
                        depth,
                        1,
                        self.filter_mask,
                    ];
                    d.cmd_push_constants(
                        cmd,
                        self.pipeline_layout,
                        vk::ShaderStageFlags::COMPUTE,
                        0,
                        bytemuck::cast_slice(&pc),
                    );
                    d.cmd_dispatch(cmd, 1, 1, 1);
                    barrier();
                    pc[7] = 0;
                    d.cmd_push_constants(
                        cmd,
                        self.pipeline_layout,
                        vk::ShaderStageFlags::COMPUTE,
                        0,
                        bytemuck::cast_slice(&pc),
                    );
                    d.cmd_dispatch_indirect(cmd, self.state.handle, 8);
                    barrier();
                }
                let mem = [vk::MemoryBarrier::default()
                    .src_access_mask(vk::AccessFlags::SHADER_WRITE)
                    .dst_access_mask(vk::AccessFlags::HOST_READ)];
                d.cmd_pipeline_barrier(
                    cmd,
                    vk::PipelineStageFlags::COMPUTE_SHADER,
                    vk::PipelineStageFlags::HOST,
                    vk::DependencyFlags::empty(),
                    &mem,
                    &[],
                    &[],
                );
            })?;
            let state = self.state.read()?;
            if state[6] != 0 {
                return Err("Vulkan frontier capacity exceeded".into());
            }
            if state[0] == 0 || state[5] == self.count {
                return self.result.read();
            }
        }
        Err(format!("Vulkan frontier exceeded {MAX_DEPTH} steps").into())
    }
}

#[cfg(test)]
mod tests {
    use super::accelerate;
    use std::collections::VecDeque;

    #[test]
    #[ignore = "requires a Vulkan compute GPU"]
    fn matches_cpu_on_a_grid_with_obstacles_and_disconnected_voxels() {
        let [nx, ny, nz] = [257usize, 7, 3];
        let slab = nx * ny;
        let count = slab * nz;
        let index = |x: usize, y: usize, z: usize| (z * ny + y) * nx + x;
        let mut occupancy = vec![0u32; count.div_ceil(32)];
        let mut targets = Vec::new();
        for i in 0..count {
            let (x, y, z) = (i % nx, i / nx % ny, i / slab);
            if x != 180 && (x != 70 || (y, z) == (2, 1)) {
                occupancy[i / 32] |= 1 << (i % 32);
                targets.push(i as u32);
            }
        }
        let mut gpu = accelerate([nx as u32, ny as u32, nz as u32], &occupancy, &targets).unwrap();
        for seeds in [vec![0], vec![0, index(256, 6, 2) as u32]] {
            let mut distance = vec![u32::MAX; count];
            let mut queue = VecDeque::new();
            for &i in &seeds {
                distance[i as usize] = 0;
                queue.push_back(i as usize);
            }
            while let Some(i) = queue.pop_front() {
                let (x, y, z) = (i % nx, i / nx % ny, i / slab);
                let adjacent = [
                    (x > 0).then(|| i - 1),
                    (x + 1 < nx).then(|| i + 1),
                    (y > 0).then(|| i - nx),
                    (y + 1 < ny).then(|| i + nx),
                    (z > 0).then(|| i - slab),
                    (z + 1 < nz).then(|| i + slab),
                ];
                for j in adjacent.into_iter().flatten() {
                    if distance[j] == u32::MAX && occupancy[j / 32] & (1 << (j % 32)) != 0 {
                        distance[j] = distance[i] + 1;
                        queue.push_back(j);
                    }
                }
            }
            let expected: Vec<_> = targets.iter().map(|&i| distance[i as usize]).collect();
            assert_eq!(gpu(&seeds).unwrap(), expected);
        }
    }
}
