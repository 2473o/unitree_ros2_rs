use r2r::unitree_go::msg::LowCmd;

// CRC32 implementation matching the C++ version
pub fn crc32_core(ptr: &[u32]) -> u32 {
    let mut crc: u32 = 0xFFFF_FFFF;
    let poly: u32 = 0x04c11db7;
    for &word in ptr {
        let mut xbit: u32 = 1 << 31;
        let mut data = word;
        for _ in 0..32 {
            if (crc & 0x8000_0000) != 0 {
                crc = (crc << 1) ^ poly;
            } else {
                crc <<= 1;
            }
            if (data & xbit) != 0 {
                crc ^= poly;
            }
            xbit >>= 1;
        }
    }
    crc
}

// Convert LowCmd into raw 32-bit word slice and compute crc like C++ version
pub fn get_crc(msg: &mut LowCmd) {
    // Build a raw layout identical to the C++ LowCmd struct
    // We cannot rely on repr(C) here, so we assemble a byte buffer
    // in the exact field order and sizes, then compute crc over u32 words

    let mut buf: Vec<u8> = Vec::with_capacity(std::mem::size_of::<u32>() * 128);

    // head[2]
    buf.extend_from_slice(&msg.head);
    // level_flag, frame_reserve
    buf.push(msg.level_flag);
    buf.push(msg.frame_reserve);

    // sn[2], version[2] as u32 little-endian
    for v in &msg.sn { buf.extend_from_slice(&v.to_le_bytes()); }
    for v in &msg.version { buf.extend_from_slice(&v.to_le_bytes()); }

    // bandwidth u16
    buf.extend_from_slice(&msg.bandwidth.to_le_bytes());

    // motor_cmd[20]
    for m in &msg.motor_cmd {
        buf.push(m.mode);
        buf.extend_from_slice(&m.q.to_le_bytes());
        buf.extend_from_slice(&m.dq.to_le_bytes());
        buf.extend_from_slice(&m.tau.to_le_bytes());
        buf.extend_from_slice(&m.kp.to_le_bytes());
        buf.extend_from_slice(&m.kd.to_le_bytes());
        for r in &m.reserve { buf.extend_from_slice(&r.to_le_bytes()); }
    }

    // bms_cmd
    buf.push(msg.bms_cmd.off);
    buf.extend_from_slice(&msg.bms_cmd.reserve);

    // wireless_remote[40]
    buf.extend_from_slice(&msg.wireless_remote);

    // led[12]
    buf.extend_from_slice(&msg.led);

    // fan[2]
    buf.extend_from_slice(&msg.fan);

    // gpio u8
    buf.push(msg.gpio);

    // reserve u32
    buf.extend_from_slice(&msg.reserve.to_le_bytes());

    // Pad to 4-byte alignment before computing crc over u32 words
    while buf.len() % 4 != 0 { buf.push(0); }

    // Compute len in u32 words minus last word for crc itself, like C++ (sizeof(LowCmd)>>2)-1
    // Our buffer currently excludes msg.crc; that's correct.
    let words: &[u32] = unsafe {
        std::slice::from_raw_parts(buf.as_ptr() as *const u32, buf.len() / 4)
    };

    let crc = crc32_core(words);
    msg.crc = crc;
}