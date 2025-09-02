

``` shell
TimeSpec stamp //时间戳
uint32 error_code // 状态机 sport_client::state_machine::SportState
IMUState imu_state //IMU状态
uint8 mode //运动模式
            /*
            运动模式
            0. idle, default stand
            1. balanceStand
            2. pose
            3. locomotion
            4. reserve
            5. lieDown
            6. jointLock
            7. damping
            8. recoveryStand
            9. reserve
            10. sit
            11. frontFlip
            12. frontJump
            13. frontPounc
            */
float32 progress //是否动作执行状态：0. dance false; 1. dance true
uint8 gait_type //步态类型
                /*
                步态类型
                0.idle  
                1.trot  
                2.run  
                3.climb stair  
                4.forwardDownStair   
                9.adjust
                */
float32 foot_raise_height //抬腿高度
float32[3] position //当前位置
float32 body_height //机体高度
float32[3] velocity //线速度
float32 yaw_speed //偏行速度
float32[4] range_obstacle //障碍物范围 
int16[4] foot_force //足端力数值
float32[12] foot_position_body //足端相对于机体的位置
float32[12] foot_speed_body //足端相对于机体的速度
```