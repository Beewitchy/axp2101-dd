#[allow(dead_code)]
#[only_sync]
fn read_internal<'a, Block, Error, Register, Access, Repeat>(
    op: device_driver::RegisterOperation<'a, Block, Register, u8, Access, Repeat>
) -> Result<Register, Error>
where
    Block: device_driver::Block<RegisterAddressType = u8>,
    Block::Interface: RegisterInterface<AddressType = u8, Error = Error>,
    Register: device_driver::Fieldset,
    Access: device_driver::ReadCapability,
    Repeat: device_driver::NotRepeating,
{
    op.read()
}

#[allow(dead_code)]
#[only_async]
async fn read_internal<'a, Block, Error, Register, Access, Repeat>(
    op: device_driver::RegisterOperation<'a, Block, Register, u8, Access, Repeat>
) -> Result<Register, Error>
where
    Block: device_driver::Block<RegisterAddressType = u8>,
    Block::Interface: RegisterInterface<AddressType = u8, Error = Error>,
    Register: device_driver::Fieldset,
    Access: device_driver::ReadCapability,
    Repeat: device_driver::NotRepeating,
{
    op.read_async().await
}

#[allow(dead_code)]
#[only_sync]
fn write_internal<'a, Block, Error, Register, Access, Repeat>(
    op: device_driver::RegisterOperation<'a, Block, Register, u8, Access, Repeat>,
    f: impl FnOnce(&mut Register),
) -> Result<(), Error>
where
    Block: device_driver::Block<RegisterAddressType = u8>,
    Block::Interface: RegisterInterface<AddressType = u8, Error = Error>,
    Register: device_driver::Fieldset,
    Access: device_driver::WriteCapability,
    Repeat: device_driver::NotRepeating,
{
    op.write(f)
}

#[allow(dead_code)]
#[only_async]
async fn write_internal<'a, Block, Error, Register, Access, Repeat>(
    op: device_driver::RegisterOperation<'a, Block, Register, u8, Access, Repeat>,
    f: impl FnOnce(&mut Register),
) -> Result<(), Error>
where
    Block: device_driver::Block<RegisterAddressType = u8>,
    Block::Interface: RegisterInterface<AddressType = u8, Error = Error>,
    Register: device_driver::Fieldset,
    Access: device_driver::WriteCapability,
    Repeat: device_driver::NotRepeating,
{
    op.write_async(f).await
}

#[allow(dead_code)]
#[only_sync]
fn modify_internal<'a, Block, Error, Register, Access, Repeat>(
    op: device_driver::RegisterOperation<'a, Block, Register, u8, Access, Repeat>,
    f: impl FnOnce(&mut Register),
) -> Result<(), Error>
where
    Block: device_driver::Block<RegisterAddressType = u8>,
    Block::Interface: RegisterInterface<AddressType = u8, Error = Error>,
    Register: device_driver::Fieldset,
    Access: device_driver::ReadCapability + device_driver::WriteCapability,
    Repeat: device_driver::NotRepeating,
{
    op.modify(f)
}

#[allow(dead_code)]
#[only_async]
async fn modify_internal<'a, Block, Error, Register, Access, Repeat>(
    op: device_driver::RegisterOperation<'a, Block, Register, u8, Access, Repeat>,
    f: impl FnOnce(&mut Register),
) -> Result<(), Error>
where
    Block: device_driver::Block<RegisterAddressType = u8>,
    Block::Interface: RegisterInterface<AddressType = u8, Error = Error>,
    Register: device_driver::Fieldset,
    Access: device_driver::ReadCapability + device_driver::WriteCapability,
    Repeat: device_driver::NotRepeating,
{
    op.modify_async(f).await
}