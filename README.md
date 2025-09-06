# 非官方的宇树ROS2 Rust的实现

## 生效 `unitree_ros2`

```bash
source ./env.sh
```

## 编译 `unitree_pkgs`

```bash
colcon build --packages-select unitree_api unitree_go
```

```bash
source install/setup.bash
```

## TODO List

- [x] 实现运动控制
- [x] 实现避障开/关
- [x] 实现vui
- [ ] lowlevel stand demo 【failed】
- [x] sportmodestate demo

## examples

[cmd_vel](examples/cmd_vel_demo.rs)
[high_level_state](examples/high_level_state.rs)
[lidar_control](examples/lidar_control_demo.rs)
[obsavoid](examples/obsavoid_demo.rs)
[odom](examples/odom_demo.rs)
[euler_demo](examples/sport_euler_demo.rs)
[blink](examples/vui_blink.rs)