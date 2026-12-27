#!/bin/sh
# The Python of the system is the one that knows its libraries.
for python in /usr/bin/python3 /usr/bin/python3.*; do
  "$python" -c 'import gi' 2>/dev/null && exec "$python" "$(dirname "$0")/window.py"
done
echo 'No python3 with gi: apt-get install python3-gi gir1.2-webkit2-4.1' >&2
exit 1
