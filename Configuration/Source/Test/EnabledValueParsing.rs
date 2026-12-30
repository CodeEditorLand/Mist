//! # Test::EnabledValueParsing: `Enabled_Value::Fn` accepts only the enable spellings

#[test]
fn Fn() {

	for Value in ["Enabled", "enabled", "1", "true", "On", "on"] {
		assert!(Enabled_Value::Fn(Value), "{Value} must enable the DNS server");
	}

	for Value in ["", "Disabled", "disabled", "0", "false", "Off", "Mist"] {
		assert!(
			!Enabled_Value::Fn(Value),

			"{Value:?} must not enable the DNS server"
		);
	}
}

use crate::Function::Enabled_Value;
