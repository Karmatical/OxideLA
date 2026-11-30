"""Measure the user's LWJGL OpenAL DLL using its device-free loopback API."""
import ctypes as c
import json
import math
import sys

al = c.CDLL(sys.argv[1])
al.alcGetProcAddress.argtypes = [c.c_void_p, c.c_char_p]
al.alcGetProcAddress.restype = c.c_void_p
open_loop = c.CFUNCTYPE(c.c_void_p, c.c_char_p)(al.alcGetProcAddress(None, b"alcLoopbackOpenDeviceSOFT"))
render = c.CFUNCTYPE(None, c.c_void_p, c.c_void_p, c.c_int)(al.alcGetProcAddress(None, b"alcRenderSamplesSOFT"))
al.alcCreateContext.argtypes = [c.c_void_p, c.POINTER(c.c_int)]
al.alcCreateContext.restype = c.c_void_p
al.alcMakeContextCurrent.argtypes = [c.c_void_p]
al.alcDestroyContext.argtypes = [c.c_void_p]
al.alcCloseDevice.argtypes = [c.c_void_p]
al.alGetString.restype = c.c_char_p
al.alSourcef.argtypes = [c.c_uint, c.c_int, c.c_float]
al.alSource3f.argtypes = [c.c_uint, c.c_int, c.c_float, c.c_float, c.c_float]
device = open_loop(None)
assert device, "OpenAL loopback device unavailable"
context = None
try:
    # Stereo float output, 48 kHz; use the library's default non-HRTF panner.
    attrs = (c.c_int * 7)(0x1990, 0x1501, 0x1991, 0x1406, 0x1007, 48000, 0)
    context = al.alcCreateContext(device, attrs)
    assert context
    al.alcMakeContextCurrent(context)
    version = al.alGetString(0xB002).decode()
    assert version == "1.1 ALSOFT 1.15.1", version
    al.alListenerfv(0x100F, (c.c_float * 6)(0, 0, 1, 0, 1, 0))
    buffer = c.c_uint()
    al.alGenBuffers(1, c.byref(buffer))
    pcm = (c.c_short * 8192)(*([16384] * 8192))
    al.alBufferData(buffer, 0x1101, pcm, c.sizeof(pcm), 48000)
    cases = []
    positions = [[0, 0, 0], [0, 1e-8, 0], [0, 8, 0], [0, -8, 0]]
    positions += [[8 * math.sin(math.radians(a)), y, 8 * math.cos(math.radians(a))]
                  for y in [0, 4, 16] for a in range(-180, 181, 15)]
    for position in positions:
        source = c.c_uint()
        al.alGenSources(1, c.byref(source))
        al.alSourcei(source, 0x1009, buffer)  # AL_BUFFER
        al.alSourcef(source, 0x1021, 0)  # Paulscode disables native rolloff
        al.alSource3f(source, 0x1004, *position)
        al.alSourcePlay(source)
        output = (c.c_float * (4096 * 2))()
        render(device, output, 4096)
        assert al.alGetError() == 0
        cases.append({"position": position, "gains": [output[-2] * 2, output[-1] * 2]})
        al.alSourceStop(source)
        al.alDeleteSources(1, c.byref(source))
    al.alDeleteBuffers(1, c.byref(buffer))
    with open(sys.argv[2], "w") as f:
        json.dump({"version": version, "cases": cases}, f, indent=2)
        f.write("\n")
    print(f"Measured {len(cases)} positions with {version}")
finally:
    al.alcMakeContextCurrent(None)
    if context:
        al.alcDestroyContext(context)
    al.alcCloseDevice(device)
