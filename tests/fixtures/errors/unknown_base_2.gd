# Fixture: a second class that extends a base class that does not exist in any DB or source file.
# Used by test_errors_from_multiple_files_all_collected to verify that the pipeline
# collects errors from all files, not just the first one.
class_name UnknownBaseClass2
extends AnotherNonexistentBase
