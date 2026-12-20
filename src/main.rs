fn main() {
    //logging for wgpu
    env_logger::init();

    let instance = wgpu::Instance::new(wgpu::InstanceDescriptor {
        backends: wgpu::Backends::all(),
        ..Default::default()
    });

    /* Printing Gpu info disabled for now, as it is not needed
    println!("-- GPUs found --");
    for adapter in instance.enumerate_adapters(wgpu::Backends::all()) {
        let info = adapter.get_info();
        println!("Name:\t\t {}", info.name);
        println!("Backend:\t\t {:?}", info.backend);
        println!("Type:\t {:?}", info.device_type);
        println!("Driver:\t\t {} {}", info.driver, info.driver_info);

        let limits = adapter.limits();

        println!(
            "Max texture size:\t\t {:?}",
            limits.max_texture_dimension_2d
        );
        println!("Max buffer size:\t\t {:?}", limits.max_buffer_size);
        println!("Max bind groups:\t\t {:?}", limits.max_bind_groups);
        println!(
            "Max vertex attributes:\t\t {:?}",
            limits.max_vertex_attributes
        );
        println!(
            "Max compute groups:\t\t {:?}",
            limits.max_compute_workgroup_size_x
        );

        println!()
    }*/

    let adapter = pollster::block_on(instance.request_adapter(&wgpu::RequestAdapterOptions {
        power_preference: wgpu::PowerPreference::HighPerformance,
        compatible_surface: None,
        force_fallback_adapter: false,
    }))
    .expect("No suitible GPU found");

    println!("Choose GPU: {}", adapter.get_info().name);
}
