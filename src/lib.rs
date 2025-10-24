#![allow(non_camel_case_types)]
use core::mem::size_of;

type MPU6050_Register_Value = i16;
type MPU6050_Value = f32;

const MPU6050_TEMPERATURE_SCALE: MPU6050_Value = 340.0;

#[derive(Copy, Clone, Debug)]
pub enum MPU6050_I2C_Slave {
    SLV0,
    SLV1,
    SLV2,
    SLV3,
    SLV4,
}

#[derive(Copy, Clone, Debug)]
pub enum MPU6050_Registers {
    SELF_TEST_X,
    SELF_TEST_Y,
    SELF_TEST_Z,
    SELF_TEST_A,
    SMPLRT_DIV,
    CONFIG,
    GYRO_CONFIG,
    ACCEL_CONFIG,
    FIFO_EN,
    I2C_MST_CTRL,
    I2C_SLV_ADDR(MPU6050_I2C_Slave),
    I2C_SLV_REG(MPU6050_I2C_Slave),
    I2C_SLV_CTRL(MPU6050_I2C_Slave),
    I2C_MST_STATUS,
    INT_PIN_CFG,
    INT_ENABLE,
    INT_STATUS,
    ACCEL_XOUT_H,
    ACCEL_XOUT_L,
    ACCEL_YOUT_H,
    ACCEL_YOUT_L,
    ACCEL_ZOUT_H,
    ACCEL_ZOUT_L,
    TEMP_OUT_H,
    TEMP_OUT_L,
    GYRO_XOUT_H,
    GYRO_XOUT_L,
    GYRO_YOUT_H,
    GYRO_YOUT_L,
    GYRO_ZOUT_H,
    GYRO_ZOUT_L,
    EXT_SENS_DATA(u8),
    I2C_SLV_DO(MPU6050_I2C_Slave),
    I2C_MST_DELAY_CTRL,
    SIGNAL_PATH_RESET,
    USER_CTRL,
    PWR_MGMT_1,
    PWR_MGMT_2,
    FIFO_COUNTH,
    FIFO_COUNTL,
    FIFO_R_W,
    WHO_AM_I,
}

#[derive(Copy, Clone, Debug)]
pub enum Accel_Scale_Gs {
    Scale_2G,
    Scale_4G,
    Scale_8G,
    Scale_16G,
}

#[derive(Copy, Clone, Debug)]
pub enum Gyro_Scale_Degrees {
    Scale_250,
    Scale_500,
    Scale_1000,
    Scale_2000,
}

impl From<Accel_Scale_Gs> for MPU6050_Value {
    fn from(s: Accel_Scale_Gs) -> Self {
        match s {
            Accel_Scale_Gs::Scale_2G => 16384.0,
            Accel_Scale_Gs::Scale_4G => 8192.0,
            Accel_Scale_Gs::Scale_8G => 4096.0,
            Accel_Scale_Gs::Scale_16G => 2048.0,
        }
    }
}

impl From<Accel_Scale_Gs> for u8 {
    fn from(s: Accel_Scale_Gs) -> Self {
        match s {
            Accel_Scale_Gs::Scale_2G => 0,
            Accel_Scale_Gs::Scale_4G => 1,
            Accel_Scale_Gs::Scale_8G => 2,
            Accel_Scale_Gs::Scale_16G => 3,
        }
    }
}

impl From<Gyro_Scale_Degrees> for MPU6050_Value {
    fn from(s: Gyro_Scale_Degrees) -> Self {
        match s {
            Gyro_Scale_Degrees::Scale_250 => 131.0,
            Gyro_Scale_Degrees::Scale_500 => 65.5,
            Gyro_Scale_Degrees::Scale_1000 => 32.8,
            Gyro_Scale_Degrees::Scale_2000 => 16.4,
        }
    }
}

impl From<Gyro_Scale_Degrees> for u8 {
    fn from(s: Gyro_Scale_Degrees) -> Self {
        match s {
            Gyro_Scale_Degrees::Scale_250 => 0,
            Gyro_Scale_Degrees::Scale_500 => 1,
            Gyro_Scale_Degrees::Scale_1000 => 2,
            Gyro_Scale_Degrees::Scale_2000 => 3,
        }
    }
}

impl From<MPU6050_Registers> for u8 {
    fn from(r: MPU6050_Registers) -> Self {
        match r {
            MPU6050_Registers::SELF_TEST_X => 0x0D,
            MPU6050_Registers::SELF_TEST_Y => 0x0E,
            MPU6050_Registers::SELF_TEST_Z => 0x0F,
            MPU6050_Registers::SELF_TEST_A => 0x10,
            MPU6050_Registers::SMPLRT_DIV => 0x19,
            MPU6050_Registers::CONFIG => 0x1A,
            MPU6050_Registers::GYRO_CONFIG => 0x1B,
            MPU6050_Registers::ACCEL_CONFIG => 0x1C,
            MPU6050_Registers::FIFO_EN => 0x23,
            MPU6050_Registers::I2C_MST_CTRL => 0x24,
            MPU6050_Registers::I2C_SLV_ADDR(s) => match s {
                MPU6050_I2C_Slave::SLV0 => 0x25,
                MPU6050_I2C_Slave::SLV1 => 0x28,
                MPU6050_I2C_Slave::SLV2 => 0x2B,
                MPU6050_I2C_Slave::SLV3 => 0x2E,
                MPU6050_I2C_Slave::SLV4 => 0x31,
            },
            MPU6050_Registers::I2C_SLV_REG(s) => match s {
                MPU6050_I2C_Slave::SLV0 => 0x26,
                MPU6050_I2C_Slave::SLV1 => 0x29,
                MPU6050_I2C_Slave::SLV2 => 0x2C,
                MPU6050_I2C_Slave::SLV3 => 0x2F,
                MPU6050_I2C_Slave::SLV4 => 0x32,
            },
            MPU6050_Registers::I2C_SLV_CTRL(s) => match s {
                MPU6050_I2C_Slave::SLV0 => 0x27,
                MPU6050_I2C_Slave::SLV1 => 0x2A,
                MPU6050_I2C_Slave::SLV2 => 0x2D,
                MPU6050_I2C_Slave::SLV3 => 0x30,
                MPU6050_I2C_Slave::SLV4 => 0x34,
            },
            MPU6050_Registers::I2C_MST_STATUS => 0x36,
            MPU6050_Registers::INT_PIN_CFG => 0x37,
            MPU6050_Registers::INT_ENABLE => 0x38,
            MPU6050_Registers::INT_STATUS => 0x3A,
            MPU6050_Registers::ACCEL_XOUT_H => 0x3B,
            MPU6050_Registers::ACCEL_XOUT_L => 0x3C,
            MPU6050_Registers::ACCEL_YOUT_H => 0x3D,
            MPU6050_Registers::ACCEL_YOUT_L => 0x3E,
            MPU6050_Registers::ACCEL_ZOUT_H => 0x3F,
            MPU6050_Registers::ACCEL_ZOUT_L => 0x40,
            MPU6050_Registers::TEMP_OUT_H => 0x41,
            MPU6050_Registers::TEMP_OUT_L => 0x42,
            MPU6050_Registers::GYRO_XOUT_H => 0x43,
            MPU6050_Registers::GYRO_XOUT_L => 0x44,
            MPU6050_Registers::GYRO_YOUT_H => 0x45,
            MPU6050_Registers::GYRO_YOUT_L => 0x46,
            MPU6050_Registers::GYRO_ZOUT_H => 0x47,
            MPU6050_Registers::GYRO_ZOUT_L => 0x48,
            MPU6050_Registers::EXT_SENS_DATA(n) => {
                if n > 23 {
                    unimplemented!()
                }

                0x49 + n
            }
            MPU6050_Registers::I2C_SLV_DO(s) => match s {
                MPU6050_I2C_Slave::SLV0 => 0x63,
                MPU6050_I2C_Slave::SLV1 => 0x64,
                MPU6050_I2C_Slave::SLV2 => 0x65,
                MPU6050_I2C_Slave::SLV3 => 0x66,
                MPU6050_I2C_Slave::SLV4 => 0x33,
            },
            MPU6050_Registers::I2C_MST_DELAY_CTRL => 0x67,
            MPU6050_Registers::SIGNAL_PATH_RESET => 0x68,
            MPU6050_Registers::USER_CTRL => 0x6A,
            MPU6050_Registers::PWR_MGMT_1 => 0x6B,
            MPU6050_Registers::PWR_MGMT_2 => 0x6C,
            MPU6050_Registers::FIFO_COUNTH => 0x72,
            MPU6050_Registers::FIFO_COUNTL => 0x73,
            MPU6050_Registers::FIFO_R_W => 0x74,
            MPU6050_Registers::WHO_AM_I => 0x75,
        }
    }
}

pub fn to_reg(be_bytes: &[u8; size_of::<MPU6050_Register_Value>()]) -> MPU6050_Register_Value {
    MPU6050_Register_Value::from_be_bytes(*be_bytes)
}

pub fn to_celcius(reg: MPU6050_Register_Value) -> MPU6050_Value {
    (reg as MPU6050_Value).mul_add(MPU6050_TEMPERATURE_SCALE.recip(), 36.53)
}

pub fn saturating_to_celcius(reg: MPU6050_Register_Value) -> MPU6050_Value {
    to_celcius(reg).clamp(-40.0, 85.0)
}

pub fn to_accel_gs(reg: MPU6050_Register_Value, s: &Accel_Scale_Gs) -> MPU6050_Value {
    (reg as MPU6050_Value) / Into::<MPU6050_Value>::into(*s)
}

pub fn to_accel_ms2(
    reg: MPU6050_Register_Value,
    s: &Accel_Scale_Gs,
    g: MPU6050_Value,
) -> MPU6050_Value {
    to_accel_gs(reg, s) * g
}

pub fn to_accel_ms2_assumed_g(reg: MPU6050_Register_Value, s: &Accel_Scale_Gs) -> MPU6050_Value {
    // ms2 == meters / (second * second)
    const EARTH_GRAVITY_MS2: MPU6050_Value = 9.80665;

    to_accel_ms2(reg, s, EARTH_GRAVITY_MS2)
}

pub fn to_gyro_deg(reg: MPU6050_Register_Value, s: &Gyro_Scale_Degrees) -> MPU6050_Value {
    (reg as MPU6050_Value) / Into::<MPU6050_Value>::into(*s)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn test_floating_eq(v1: MPU6050_Value, v2: MPU6050_Value, res: MPU6050_Value) {
        assert!((v1 - v2).abs() <= res);
    }

    fn test_temp_eq(t1: MPU6050_Value, t2: MPU6050_Value) {
        test_floating_eq(t1, t2, MPU6050_TEMPERATURE_SCALE);
    }

    #[test]
    fn test_temp_bytes() {
        test_temp_eq(to_celcius(to_reg(&[0, 0])), 36.53);
        test_temp_eq(to_celcius(to_reg(&[255, 255])), 36.527058);
        test_temp_eq(to_celcius(to_reg(&[0x80, 0x00])), -59.846474);
        test_temp_eq(to_celcius(to_reg(&[0, 10])), 36.55941);
        test_temp_eq(
            to_celcius(to_reg(&[0, 10])),
            to_celcius(to_reg(&[0, 0])) + 10.0 / 340.0,
        );
        test_temp_eq(to_celcius(to_reg(&[0x7f, 0xff])), 132.90353);
    }

    #[test]
    fn test_temp_reg() {
        // mirrors the bytes case above
        test_temp_eq(to_celcius(0), 36.53);
        test_temp_eq(to_celcius(-1), 36.527058);
        test_temp_eq(to_celcius(MPU6050_Register_Value::MIN), -59.846474);
        test_temp_eq(to_celcius(10), 36.55941);
        test_temp_eq(to_celcius(10), to_celcius(0) + 10.0 / 340.0);
        test_temp_eq(to_celcius(MPU6050_Register_Value::MAX), 132.90353);
    }

    #[test]
    fn test_temp_limits() {
        // the sensor range is [-40, 85] C
        test_temp_eq(to_celcius(-26020), -39.999416);
        test_temp_eq(to_celcius(-26021), -40.002357);
        test_temp_eq(to_celcius(16479), 84.99765);
        test_temp_eq(to_celcius(16480), 85.00059);
    }

    #[test]
    fn test_temp_saturating() {
        test_temp_eq(saturating_to_celcius(MPU6050_Register_Value::MIN), -40.0);

        // these numbers are chosen to produce values slightly outside the sensor range
        test_temp_eq(
            saturating_to_celcius(-26021),
            saturating_to_celcius(MPU6050_Register_Value::MIN),
        );
        test_temp_eq(
            saturating_to_celcius(16480),
            saturating_to_celcius(MPU6050_Register_Value::MAX),
        );

        test_temp_eq(saturating_to_celcius(MPU6050_Register_Value::MAX), 85.0);
    }
}

