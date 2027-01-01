## Status
- Saving in place (#1251): a pipe or device is refused also when somebody reads it. The test for it failed now and then, most likely as another test's process held the pipe open for a moment.
