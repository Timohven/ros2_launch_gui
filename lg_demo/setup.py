from setuptools import setup

name = 'lg_demo'
setup(
    name=name,
    version='0.1.0',
    packages=[name],
    data_files=[
        ('share/ament_index/resource_index/packages', ['resource/' + name]),
        ('share/' + name, ['package.xml']),
        ('share/' + name + '/launch', ['launch/demo.launch.py']),
    ],
    install_requires=['setuptools'],
    entry_points={'console_scripts': [
        'talker = lg_demo.talker:main',
        'listener = lg_demo.listener:main',
    ]},
)
