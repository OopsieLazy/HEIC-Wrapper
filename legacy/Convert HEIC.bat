@echo off
REM Drag a folder of HEIC photos onto this file, or double-click it and paste the folder path.
REM Extra options can be added after the folder, e.g.  "Convert HEIC.bat" "C:\Photos" --recursive

where py >nul 2>nul
if %errorlevel%==0 (set PY=py) else (set PY=python)

%PY% -c "import PIL, pillow_heif" >nul 2>nul
if not %errorlevel%==0 (
    echo Installing pillow and pillow-heif ^(one-time^)...
    %PY% -m pip install --upgrade pillow pillow-heif
)

%PY% "%~dp0heic_to_jpg.py" %*
echo.
pause
