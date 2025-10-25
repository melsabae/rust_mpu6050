use i2cdev::linux::{LinuxI2CDevice,LinuxI2CMessage};
use i2cdev::core::{I2CTransfer, I2CMessage};

use mpu6050;

fn main() -> std::io::Result<()> {
    let mpu6050_addr = 0x68;
    let mpu6050_begin_reg = Into::<u8>::into(mpu6050::Register::ACCEL_XOUT_H);
    let mpu6050_end_reg = Into::<u8>::into(mpu6050::Register::GYRO_ZOUT_L);
    let length = (mpu6050_end_reg - mpu6050_begin_reg) as usize + 1;

    let scale_a = mpu6050::Accel_Scale_Gs::Scale_2G; // default
    let scale_g = mpu6050::Gyro_Scale_Degrees::Scale_250; // default

    let mut device = LinuxI2CDevice::new("/dev/i2c-1", mpu6050_addr)?;
    let write_buf = &[mpu6050_begin_reg];

    loop {
        let mut buf: &mut [u8] = &mut [0_u8; 14];

        assert!(length == buf.len());

        let mut msgs = [
            LinuxI2CMessage::write(write_buf).with_address(mpu6050_addr),
            LinuxI2CMessage::read(&mut buf).with_address(mpu6050_addr),
        ];

        device.transfer(&mut msgs)?;

        let accel_x = mpu6050::to_reg(&[buf[ 0],buf[ 1]]);
        let accel_y = mpu6050::to_reg(&[buf[ 2],buf[ 3]]);
        let accel_z = mpu6050::to_reg(&[buf[ 4],buf[ 5]]);
        let temp    = mpu6050::to_reg(&[buf[ 6],buf[ 7]]);
        let gyro_x  = mpu6050::to_reg(&[buf[ 8],buf[ 9]]);
        let gyro_y  = mpu6050::to_reg(&[buf[10],buf[11]]);
        let gyro_z  = mpu6050::to_reg(&[buf[12],buf[13]]);

        let accel_x = mpu6050::to_accel_ms2_assumed_g(accel_x, &scale_a);
        let accel_y = mpu6050::to_accel_ms2_assumed_g(accel_y, &scale_a);
        let accel_z = mpu6050::to_accel_ms2_assumed_g(accel_z, &scale_a);
        let temp = mpu6050::to_celcius(temp);
        let gyro_x = mpu6050::to_gyro_deg(gyro_x, &scale_g);
        let gyro_y = mpu6050::to_gyro_deg(gyro_y, &scale_g);
        let gyro_z = mpu6050::to_gyro_deg(gyro_z, &scale_g);

        println!("Accelerometer data");
        println!("x: {}", accel_x);
        println!("y: {}", accel_y);
        println!("z: {}", accel_z);

        println!("Gyroscope data");
        println!("x: {}", gyro_x);
        println!("y: {}", gyro_y);
        println!("z: {}", gyro_z);

        println!("Temp: {} C", temp);

        std::thread::sleep(std::time::Duration::from_millis(500));
    }
}

