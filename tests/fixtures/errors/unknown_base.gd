# Fixture: a class that extends a base class that does not exist in any DB or source file.
# Used by test_build_error_unknown_base to verify RegistryError::UnknownBase is produced.
class_name UnknownBaseClass
extends SomeNonexistentBase
